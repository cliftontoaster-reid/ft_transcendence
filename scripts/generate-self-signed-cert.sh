#!/bin/bash
# generate-self-signed-cert.sh
# Generates a self-signed certificate with SAN for the given domains
# Outputs to /etc/nginx/certs/default.crt and /etc/nginx/certs/default.key

set -euo pipefail

DOMAINS="${SELF_SIGNED_DOMAINS:-localhost,127.0.0.1}"
CERT_DIR="${CERT_DIR:-/etc/nginx/certs}"
CERT_FILE="$CERT_DIR/default.crt"
KEY_FILE="$CERT_DIR/default.key"

mkdir -p "$CERT_DIR"

# Skip if cert already exists and is valid
if [[ -f "$CERT_FILE" && -f "$KEY_FILE" ]]; then
  # Check if cert is still valid (not expired)
  if openssl x509 -checkend 0 -noout -in "$CERT_FILE" >/dev/null 2>&1; then
    # Check if cert has the right domains - normalize both for comparison
    CURRENT_SAN=$(openssl x509 -noout -ext subjectAltName -in "$CERT_FILE" 2>/dev/null | tail -n +2 | tr -d ' ' | sed 's/IPAddress:/IP:/g')
    # Build requested SAN properly - each domain once, as DNS or IP
    REQUESTED_SAN=""
    IFS=',' read -ra DOMAIN_ARRAY <<< "$DOMAINS"
    i=1
    for domain in "${DOMAIN_ARRAY[@]}"; do
      domain=$(echo "$domain" | xargs)  # trim whitespace
      if [[ -z "$domain" ]]; then
        continue
      fi
      if [[ $domain =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
        entry="IP:$domain"
      else
        entry="DNS:$domain"
      fi
      if [[ -z "$REQUESTED_SAN" ]]; then
        REQUESTED_SAN="$entry"
      else
        REQUESTED_SAN="${REQUESTED_SAN},$entry"
      fi
    done
    if [[ "$CURRENT_SAN" == "$REQUESTED_SAN" ]]; then
      echo "Valid certificate already exists for domains: $DOMAINS"
      exit 0
    fi
  fi
fi

echo "Generating self-signed certificate for domains: $DOMAINS"

# Create OpenSSL config with SAN
cat > /tmp/openssl.cnf <<EOF
[req]
distinguished_name = req_distinguished_name
req_extensions = v3_req
prompt = no

[req_distinguished_name]
CN = ${DOMAINS%%,*}

[v3_req]
subjectAltName = @alt_names

[alt_names]
EOF

# Add each domain as DNS or IP
IFS=',' read -ra DOMAIN_ARRAY <<< "$DOMAINS"
i=1
for domain in "${DOMAIN_ARRAY[@]}"; do
  domain=$(echo "$domain" | xargs)  # trim whitespace
  if [[ -z "$domain" ]]; then
    continue
  fi
  if [[ $domain =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "IP.$i = $domain" >> /tmp/openssl.cnf
  else
    echo "DNS.$i = $domain" >> /tmp/openssl.cnf
  fi
  ((i++))
done

openssl req -x509 -nodes -days 365 -newkey rsa:2048 \
  -keyout "$KEY_FILE" \
  -out "$CERT_FILE" \
  -config /tmp/openssl.cnf \
  -extensions v3_req \
  -subj "/CN=${DOMAINS%%,*}"

# Set permissions
chmod 644 "$CERT_FILE"
chmod 600 "$KEY_FILE"

echo "Certificate generated at $CERT_FILE"
echo "Private key generated at $KEY_FILE"

# Display cert info
openssl x509 -noout -text -in "$CERT_FILE" | grep -A1 "Subject Alternative Name"