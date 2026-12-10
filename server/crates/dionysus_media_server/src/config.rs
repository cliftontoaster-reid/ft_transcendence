use std::path::PathBuf;
/// Runtime configuration, all from env with sane defaults.
///
/// The media server serves imported media files directly over HTTP with
/// Range support. No encoder is contacted at playback time.
#[derive(Debug, Clone)]
pub struct AppConfig {
  pub media_root: PathBuf,
  /// Origin allowed to read media assets from the browser.
  pub cors_allowed_origin: String,
}

fn env_str(key: &str, default: &str) -> String {
  std::env::var(key).unwrap_or_else(|_| default.to_string())
}

impl AppConfig {
  pub fn from_env() -> Self {
    Self {
      media_root: PathBuf::from(env_str("MEDIA_ROOT", "./media")),
      cors_allowed_origin: env_str("CORS_ALLOWED_ORIGIN", "*"),
    }
  }
}
