use dionysus_playback::service::PlaybackServiceImpl;
use dionysus_proto::dionysus::playback::v1::playback_service_server::PlaybackServiceServer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
  tracing_subscriber::fmt()
    .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
    .init();

  let addr: std::net::SocketAddr = std::env::var("PLAYBACK_LISTEN_ADDR")
    .unwrap_or_else(|_| "127.0.0.1:50054".to_string())
    .parse()?;
  let media_server_public_url = std::env::var("MEDIA_SERVER_PUBLIC_URL")
    .unwrap_or_else(|_| "http://localhost:8001".to_string());

  // Panics when DATABASE_URL is missing or unreachable: the service is useless without it.
  let connection = dionysus_db::establish_connection();

  tracing::info!(%addr, %media_server_public_url, "starting PlaybackService");

  tonic::transport::Server::builder()
    .add_service(PlaybackServiceServer::new(PlaybackServiceImpl::new(
      connection,
      media_server_public_url,
    )))
    .serve(addr)
    .await?;

  Ok(())
}
