//! Redis-backed watch queue.
//!
//! Pending paths live in a sorted set whose score is the earliest time (epoch
//! milliseconds) the path may be imported; that one set doubles as the debounce
//! window and the retry schedule. A hash keeps per-path attempt state so a
//! restart resumes the same backoff and a permanently broken file can be
//! parked instead of retried forever.

use std::time::Duration;

use redis::aio::MultiplexedConnection;
use serde::{Deserialize, Serialize};

const DEFAULT_PREFIX: &str = "dionysus:importer";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathState {
  pub attempts: u32,
  pub last_error: Option<String>,
  pub failed: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum QueueError {
  #[error("redis: {0}")]
  Redis(#[from] redis::RedisError),
  #[error("queue state: {0}")]
  Json(#[from] serde_json::Error),
}

/// Exponential backoff: `base * 2^(attempt - 1)`, capped at `max`.
pub fn retry_delay(base: Duration, max: Duration, attempt: u32) -> Duration {
  let exponent = attempt.saturating_sub(1).min(31);
  base.saturating_mul(1u32 << exponent).min(max)
}

pub struct Queue {
  client: redis::Client,
  conn: Option<MultiplexedConnection>,
  pending_key: String,
  state_key: String,
}

impl Queue {
  pub fn new(url: &str) -> Result<Self, QueueError> {
    Self::with_prefix(url, DEFAULT_PREFIX)
  }

  pub fn with_prefix(url: &str, prefix: &str) -> Result<Self, QueueError> {
    Ok(Self {
      client: redis::Client::open(url)?,
      conn: None,
      pending_key: format!("{prefix}:pending"),
      state_key: format!("{prefix}:state"),
    })
  }

  /// Connect (or reuse the existing connection). A failed command drops the
  /// cached handle so the next call reconnects.
  async fn connection(&mut self) -> Result<MultiplexedConnection, QueueError> {
    if let Some(conn) = &self.conn {
      return Ok(conn.clone());
    }
    let conn = self.client.get_multiplexed_async_connection().await?;
    self.conn = Some(conn.clone());
    Ok(conn)
  }

  fn disconnect(&mut self) {
    self.conn = None;
  }

  pub async fn ping(&mut self) -> Result<(), QueueError> {
    let mut conn = self.connection().await?;
    let result = redis::cmd("PING")
      .query_async::<String>(&mut conn)
      .await;
    match result {
      Ok(_) => Ok(()),
      Err(err) => {
        self.disconnect();
        Err(err.into())
      }
    }
  }

  /// Schedule `path` at `at_ms`, replacing any earlier schedule.
  pub async fn enqueue(&mut self, path: &str, at_ms: i64) -> Result<(), QueueError> {
    let mut conn = self.connection().await?;
    let result = redis::cmd("ZADD")
      .arg(&self.pending_key)
      .arg(at_ms)
      .arg(path)
      .query_async::<i64>(&mut conn)
      .await;
    if let Err(err) = result {
      self.disconnect();
      return Err(err.into());
    }
    Ok(())
  }

  /// Add `path` only when it is not already queued. Used by the startup rescan
  /// so it cannot clobber a persisted retry schedule.
  pub async fn enqueue_if_absent(&mut self, path: &str, at_ms: i64) -> Result<(), QueueError> {
    let mut conn = self.connection().await?;
    let result = redis::cmd("ZADD")
      .arg(&self.pending_key)
      .arg("NX")
      .arg(at_ms)
      .arg(path)
      .query_async::<i64>(&mut conn)
      .await;
    if let Err(err) = result {
      self.disconnect();
      return Err(err.into());
    }
    Ok(())
  }

  /// Paths whose scheduled time is at or before `now_ms`, oldest first.
  pub async fn due(&mut self, now_ms: i64, limit: usize) -> Result<Vec<String>, QueueError> {
    let mut conn = self.connection().await?;
    let result = redis::cmd("ZRANGEBYSCORE")
      .arg(&self.pending_key)
      .arg("-inf")
      .arg(now_ms)
      .arg("LIMIT")
      .arg(0)
      .arg(limit)
      .query_async::<Vec<String>>(&mut conn)
      .await;
    match result {
      Ok(paths) => Ok(paths),
      Err(err) => {
        self.disconnect();
        Err(err.into())
      }
    }
  }

  pub async fn get_state(&mut self, path: &str) -> Result<Option<PathState>, QueueError> {
    let mut conn = self.connection().await?;
    let result = redis::cmd("HGET")
      .arg(&self.state_key)
      .arg(path)
      .query_async::<Option<String>>(&mut conn)
      .await;
    match result {
      Ok(Some(raw)) => Ok(Some(serde_json::from_str(&raw)?)),
      Ok(None) => Ok(None),
      Err(err) => {
        self.disconnect();
        Err(err.into())
      }
    }
  }

  /// Insert/replace `path` and its state in one transaction.
  pub async fn schedule(
    &mut self,
    path: &str,
    at_ms: i64,
    state: &PathState,
  ) -> Result<(), QueueError> {
    let payload = serde_json::to_string(state)?;
    let mut conn = self.connection().await?;
    let result = redis::pipe()
      .cmd("ZADD")
      .arg(&self.pending_key)
      .arg(at_ms)
      .arg(path)
      .ignore()
      .cmd("HSET")
      .arg(&self.state_key)
      .arg(path)
      .arg(payload)
      .ignore()
      .query_async::<()>(&mut conn)
      .await;
    if let Err(err) = result {
      self.disconnect();
      return Err(err.into());
    }
    Ok(())
  }

  /// Keep the final error for observability, but stop scheduling the path.
  pub async fn mark_failed(&mut self, path: &str, state: &PathState) -> Result<(), QueueError> {
    let payload = serde_json::to_string(state)?;
    let mut conn = self.connection().await?;
    let result = redis::pipe()
      .cmd("ZREM")
      .arg(&self.pending_key)
      .arg(path)
      .ignore()
      .cmd("HSET")
      .arg(&self.state_key)
      .arg(path)
      .arg(payload)
      .ignore()
      .query_async::<()>(&mut conn)
      .await;
    if let Err(err) = result {
      self.disconnect();
      return Err(err.into());
    }
    Ok(())
  }

  /// Forget a path completely, after a successful import or when it vanished.
  pub async fn remove(&mut self, path: &str) -> Result<(), QueueError> {
    let mut conn = self.connection().await?;
    let result = redis::pipe()
      .cmd("ZREM")
      .arg(&self.pending_key)
      .arg(path)
      .ignore()
      .cmd("HDEL")
      .arg(&self.state_key)
      .arg(path)
      .ignore()
      .query_async::<()>(&mut conn)
      .await;
    if let Err(err) = result {
      self.disconnect();
      return Err(err.into());
    }
    Ok(())
  }

  /// Forget retry history, keeping the path queued.
  pub async fn clear_state(&mut self, path: &str) -> Result<(), QueueError> {
    let mut conn = self.connection().await?;
    let result = redis::cmd("HDEL")
      .arg(&self.state_key)
      .arg(path)
      .query_async::<i64>(&mut conn)
      .await;
    if let Err(err) = result {
      self.disconnect();
      return Err(err.into());
    }
    Ok(())
  }

  /// Drop both keys; only used by integration tests.
  #[cfg(test)]
  pub(crate) async fn clear(&mut self) -> Result<(), QueueError> {
    let mut conn = self.connection().await?;
    let result = redis::cmd("DEL")
      .arg(&self.pending_key)
      .arg(&self.state_key)
      .query_async::<i64>(&mut conn)
      .await;
    if let Err(err) = result {
      self.disconnect();
      return Err(err.into());
    }
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn backoff_doubles_and_caps() {
    let base = Duration::from_secs(30);
    let max = Duration::from_secs(600);
    assert_eq!(retry_delay(base, max, 0), Duration::from_secs(30));
    assert_eq!(retry_delay(base, max, 1), Duration::from_secs(30));
    assert_eq!(retry_delay(base, max, 2), Duration::from_secs(60));
    assert_eq!(retry_delay(base, max, 3), Duration::from_secs(120));
    assert_eq!(retry_delay(base, max, 10), max);
    assert_eq!(retry_delay(base, max, u32::MAX), max);
  }

  /// Requires a running Redis (CI provides one); skipped when REDIS_URL is
  /// unset.
  #[tokio::test]
  async fn queue_roundtrip() {
    let Ok(url) = std::env::var("REDIS_URL") else {
      eprintln!("skipping queue_roundtrip: REDIS_URL is not set");
      return;
    };
    let prefix = format!("dionysus:test:{}", uuid::Uuid::new_v4());
    let mut queue = Queue::with_prefix(&url, &prefix).expect("valid redis url");
    queue.ping().await.expect("redis must be reachable");

    let path = "/incoming/movie.mkv";
    queue.enqueue_if_absent(path, 100).await.unwrap();
    // NX must not move an already queued path.
    queue.enqueue_if_absent(path, 200).await.unwrap();
    assert_eq!(queue.due(150, 10).await.unwrap(), vec![path.to_string()]);
    assert!(queue.due(50, 10).await.unwrap().is_empty());

    let state = PathState {
      attempts: 2,
      last_error: Some("probe failed".to_string()),
      failed: false,
    };
    queue.schedule(path, 500, &state).await.unwrap();
    assert!(queue.due(400, 10).await.unwrap().is_empty());
    assert_eq!(queue.get_state(path).await.unwrap(), Some(state.clone()));

    queue.mark_failed(path, &state).await.unwrap();
    assert!(queue.due(1_000, 10).await.unwrap().is_empty());
    assert_eq!(queue.get_state(path).await.unwrap(), Some(state));

    queue.remove(path).await.unwrap();
    assert_eq!(queue.get_state(path).await.unwrap(), None);

    queue.clear().await.unwrap();
  }
}
