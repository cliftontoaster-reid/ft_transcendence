mod config;
mod cors;
mod images;
mod source;

use rocket::http::{ContentType, Header, Status};
use rocket::request::{self, FromRequest, Request};
use rocket::response::{self, Response, Responder};
use rocket::State;
use std::io::Cursor;
use uuid::Uuid;

use config::AppConfig;

/// Extracted `Range: bytes=start-end` header, if present.
pub struct RangeHeader(pub Option<(u64, Option<u64>)>);

#[rocket::async_trait]
impl<'r> FromRequest<'r> for RangeHeader {
  type Error = std::convert::Infallible;

  async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, Self::Error> {
    let range = request
      .headers()
      .get_one("Range")
      .and_then(|r| r.strip_prefix("bytes="))
      .and_then(|spec| {
        let mut parts = spec.split('-');
        let start = parts.next()?.parse::<u64>().ok()?;
        let end = parts.next().and_then(|e| e.parse::<u64>().ok());
        Some((start, end))
      });
    request::Outcome::Success(RangeHeader(range))
  }
}

/// `GET {base}/media/{media_id}/file` — serves the imported media file with
/// HTTP Range support so browsers can seek without DASH fragments.
#[rocket::get("/media/<media_id>/file")]
pub async fn media_file(
  media_id: &str,
  range: RangeHeader,
  config: &State<AppConfig>,
) -> Result<MediaResponse, Status> {
  let id = parse_media_id(media_id)?;
  let path = source::resolve_source(&config.media_root, &id)
    .await
    .ok_or(Status::NotFound)?;

  let metadata = tokio::fs::metadata(&path)
    .await
    .map_err(|_| Status::NotFound)?;
  let file_size = metadata.len();

  let content_type = ContentType::from_extension(
    path.extension()
      .and_then(|e| e.to_str())
      .unwrap_or("bin"),
  )
  .unwrap_or(ContentType::Binary);

  let (status, body, content_range) = match range.0 {
    Some((start, end)) if start < file_size => {
      let end = end.unwrap_or(file_size - 1).min(file_size - 1);
      let mut file = tokio::fs::File::open(&path)
        .await
        .map_err(|_| Status::NotFound)?;
      use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
      file
        .seek(SeekFrom::Start(start))
        .await
        .map_err(|_| Status::NotFound)?;
      let len = (end - start + 1) as usize;
      let mut bytes = vec![0u8; len];
      file.read_exact(&mut bytes)
        .await
        .map_err(|_| Status::NotFound)?;
      (
        Status::PartialContent,
        bytes,
        format!("bytes {}-{}/{}", start, end, file_size),
      )
    }
    Some(_) => return Err(Status::RangeNotSatisfiable),
    None => {
      let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| Status::NotFound)?;
      (Status::Ok, bytes, String::new())
    }
  };

  let mut headers = vec![
    Header::new("Accept-Ranges", "bytes"),
    Header::new("Content-Length", body.len().to_string()),
  ];
  if !content_range.is_empty() {
    headers.push(Header::new("Content-Range", content_range));
  }

  Ok(MediaResponse {
    status,
    content_type,
    body,
    headers,
  })
}

/// A media file response with custom headers (Range, Content-Range, etc.).
struct MediaResponse {
  status: Status,
  content_type: ContentType,
  body: Vec<u8>,
  headers: Vec<Header<'static>>,
}

impl<'r> Responder<'r, 'static> for MediaResponse {
  fn respond_to(self, _request: &'r Request<'_>) -> response::Result<'static> {
    let mut response = Response::build();
    response.status(self.status);
    response.header(self.content_type);
    for header in self.headers {
      response.header(header);
    }
    response.sized_body(self.body.len(), Cursor::new(self.body));
    Ok(response.finalize())
  }
}

fn parse_media_id(raw: &str) -> Result<Uuid, Status> {
  Uuid::parse_str(raw).map_err(|_| Status::BadRequest)
}

pub(crate) fn build_rocket(config: AppConfig) -> rocket::Rocket<rocket::Build> {
  let cors = cors::Cors::new(config.cors_allowed_origin.clone());
  rocket::build()
    .attach(cors)
    .manage(config)
    .mount("/", rocket::routes![media_file, images::image])
}

#[rocket::launch]
fn rocket() -> _ {
  let _ = tracing_subscriber::fmt()
    .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
    .try_init();
  build_rocket(AppConfig::from_env())
}

#[cfg(test)]
mod tests {
  use super::*;
  use rocket::http::Status;
  use rocket::local::blocking::Client;

  fn test_config() -> AppConfig {
    AppConfig {
      media_root: Default::default(),
      cors_allowed_origin: "http://localhost:3000".to_string(),
    }
  }

  #[test]
  fn cors_preflight_is_allowed() {
    let client = Client::tracked(build_rocket(test_config())).expect("valid rocket instance");
    let response = client
      .options("/media/00000000-0000-0000-0000-000000000000/file")
      .header(rocket::http::Header::new("Origin", "http://localhost:3000"))
      .header(rocket::http::Header::new(
        "Access-Control-Request-Headers",
        "range",
      ))
      .dispatch();

    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
      response.headers().get_one("Access-Control-Allow-Origin"),
      Some("http://localhost:3000")
    );
    let headers = response.headers().get_one("Access-Control-Allow-Headers").unwrap_or_default();
    assert!(headers.contains("Range"));
  }
}
