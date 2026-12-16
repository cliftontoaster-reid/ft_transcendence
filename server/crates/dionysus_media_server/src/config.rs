use std::path::PathBuf;

/// Runtime configuration, all from env with sane defaults.
#[derive(Debug, Clone)]
pub struct AppConfig {
  pub media_root: PathBuf,
}

fn env_str(key: &str, default: &str) -> String {
  std::env::var(key).unwrap_or_else(|_| default.to_string())
}

impl AppConfig {
  pub fn from_env() -> Self {
    Self {
      media_root: PathBuf::from(env_str("MEDIA_ROOT", "./media")),
    }
  }
}
