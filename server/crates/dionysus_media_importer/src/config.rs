use std::path::PathBuf;
use std::time::Duration;

/// Runtime configuration, all from env with sane defaults.
#[derive(Debug, Clone)]
pub struct ImportConfig {
  /// Where imported media lives: one `{uuid}/` directory per item.
  pub media_root: PathBuf,
  /// Directory scanned by `serve` and watched by `watch` (the `scan`
  /// subcommand takes an explicit path argument that overrides this).
  pub import_dir: PathBuf,
  /// Redis holding the watch queue and per-path retry state.
  pub redis_url: String,
  /// How long a file must be quiet after its last event before import.
  pub watch_quiet: Duration,
  /// How often the watch loop drains due queue entries.
  pub watch_tick: Duration,
  /// First retry delay after a failed import.
  pub retry_base: Duration,
  /// Upper bound for exponential retry backoff.
  pub retry_max: Duration,
  /// Attempts before a path is parked as failed.
  pub max_attempts: u32,
}

fn env_str(key: &str, default: &str) -> String {
  std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_secs(key: &str, default: u64) -> Duration {
  let secs = std::env::var(key)
    .ok()
    .and_then(|value| value.parse().ok())
    .unwrap_or(default);
  Duration::from_secs(secs)
}

fn env_u32(key: &str, default: u32) -> u32 {
  std::env::var(key)
    .ok()
    .and_then(|value| value.parse().ok())
    .unwrap_or(default)
}

impl ImportConfig {
  pub fn from_env() -> Self {
    let retry_base = env_secs("IMPORT_RETRY_BASE_SECS", 30).max(Duration::from_secs(1));
    let retry_max = env_secs("IMPORT_RETRY_MAX_SECS", 3_600).max(retry_base);

    Self {
      media_root: PathBuf::from(env_str("MEDIA_ROOT", "./media")),
      import_dir: PathBuf::from(env_str("IMPORT_DIR", "./import")),
      redis_url: env_str("REDIS_URL", "redis://127.0.0.1:6379/0"),
      watch_quiet: env_secs("WATCH_QUIET_SECS", 10),
      // `tokio::time::interval` panics on a zero period.
      watch_tick: env_secs("WATCH_TICK_SECS", 5).max(Duration::from_millis(100)),
      retry_base,
      retry_max,
      max_attempts: env_u32("IMPORT_MAX_ATTEMPTS", 5).max(1),
    }
  }
}
