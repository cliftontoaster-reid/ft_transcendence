//! Long-running import watcher: `notify` reports new/changed files, Redis
//! holds the debounce/retry queue, and the pipeline imports them one at a
//! time. Remove events are ignored on purpose — a successful import deletes
//! the source file, so reacting to removals would fight ourselves.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use notify::{Event, EventKind, RecursiveMode, Watcher};
use tokio::sync::mpsc;

use crate::config::ImportConfig;
use crate::pipeline::{FileOutcome, ImportError, Importer};
use crate::queue::{PathState, Queue, QueueError, retry_delay};
use crate::scanner::VIDEO_CONTAINER_EXTENSIONS;

/// How many due paths to drain per tick before yielding to filesystem events.
const DUE_BATCH: usize = 16;

/// File-name suffixes/markers left behind by copy tools and editors. A file
/// with a video extension can still be incomplete (`movie.part.mkv`).
const PARTIAL_MARKERS: &[&str] = &[
  ".part",
  ".partial",
  ".tmp",
  ".temp",
  ".download",
  ".crdownload",
  ".aria2",
  ".!qb",
];

#[derive(Debug, thiserror::Error)]
pub enum WatchError {
  #[error("i/o: {0}")]
  Io(#[from] std::io::Error),
  #[error("filesystem watcher: {0}")]
  Notify(#[from] notify::Error),
  #[error(transparent)]
  Queue(#[from] QueueError),
}

pub async fn run(config: &ImportConfig, dir: &Path) -> Result<(), WatchError> {
  tokio::fs::create_dir_all(dir).await?;
  tokio::fs::create_dir_all(&config.media_root).await?;
  let dir = dir.canonicalize()?;
  let media_root = config.media_root.canonicalize().ok();

  if media_root
    .as_ref()
    .is_some_and(|root| dir.starts_with(root))
  {
    tracing::warn!(
      watch = %dir.display(),
      media_root = %config.media_root.display(),
      "watch directory is inside the media root; every file will be ignored"
    );
  }

  let (tx, mut rx) = mpsc::unbounded_channel();
  let mut watcher = notify::recommended_watcher(move |event| {
    // The receiver only disappears when the loop is shutting down.
    let _ = tx.send(event);
  })?;
  watcher.watch(&dir, RecursiveMode::Recursive)?;

  let mut queue = Queue::new(&config.redis_url)?;
  while let Err(err) = queue.ping().await {
    tracing::warn!(%err, "redis unavailable; retrying");
    tokio::time::sleep(config.watch_tick).await;
  }

  tracing::info!(watch = %dir.display(), "watching for new media");
  enqueue_existing(config, &mut queue, &dir, media_root.as_deref()).await;

  let mut importer: Option<Importer> = None;
  let mut ticker = tokio::time::interval(config.watch_tick);
  ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

  loop {
    tokio::select! {
      event = rx.recv() => {
        match event {
          Some(Ok(event)) => {
            enqueue_event(config, &mut queue, &dir, media_root.as_deref(), &event).await;
          }
          Some(Err(err)) => tracing::warn!(%err, "filesystem watcher error"),
          None => break,
        }
      }
      _ = ticker.tick() => {
        process_due(config, &mut queue, &mut importer).await;
      }
    }
  }

  Ok(())
}

/// Queue every existing candidate, keeping any persisted retry schedule.
async fn enqueue_existing(
  config: &ImportConfig,
  queue: &mut Queue,
  dir: &Path,
  media_root: Option<&Path>,
) {
  let files = match crate::scanner::scan(dir) {
    Ok(files) => files,
    Err(err) => {
      tracing::warn!(%err, "startup rescan failed");
      return;
    }
  };

  let at = now_ms() + millis(config.watch_quiet);
  let mut queued = 0usize;
  for file in files {
    if !is_candidate(dir, &file.path) {
      continue;
    }
    if media_root.is_some_and(|root| is_inside(&file.path, root)) {
      continue;
    }
    let Some(path) = path_string(&file.path) else {
      tracing::warn!(path = %file.path.display(), "skipping non-UTF-8 path");
      continue;
    };
    match queue.enqueue_if_absent(&path, at).await {
      Ok(()) => queued += 1,
      Err(err) => {
        tracing::warn!(%err, "cannot queue existing file");
        break;
      }
    }
  }
  tracing::info!(queued, "startup rescan complete");
}

async fn enqueue_event(
  config: &ImportConfig,
  queue: &mut Queue,
  dir: &Path,
  media_root: Option<&Path>,
  event: &Event,
) {
  if matches!(
    event.kind,
    EventKind::Remove(_) | EventKind::Access(_) | EventKind::Other
  ) {
    return;
  }

  let at = now_ms() + millis(config.watch_quiet);
  for path in &event.paths {
    if !is_candidate(dir, path) {
      continue;
    }
    if media_root.is_some_and(|root| is_inside(path, root)) {
      continue;
    }
    let Ok(metadata) = tokio::fs::metadata(path).await else {
      continue;
    };
    if !metadata.is_file() {
      continue;
    }
    let Some(path_str) = path_string(path) else {
      tracing::warn!(path = %path.display(), "skipping non-UTF-8 path");
      continue;
    };

    if let Err(err) = queue.enqueue(&path_str, at).await {
      tracing::warn!(path = %path.display(), %err, "cannot queue file");
      continue;
    }
    // A write event starts a fresh attempt epoch; older retry history no
    // longer describes this content.
    if let Err(err) = queue.clear_state(&path_str).await {
      tracing::warn!(path = %path.display(), %err, "cannot clear retry state");
    }
    tracing::debug!(path = %path.display(), "queued media file");
  }
}

async fn process_due(config: &ImportConfig, queue: &mut Queue, importer: &mut Option<Importer>) {
  let due = match queue.due(now_ms(), DUE_BATCH).await {
    Ok(due) => due,
    Err(err) => {
      tracing::warn!(%err, "cannot read import queue");
      return;
    }
  };

  let mut due = due.into_iter();
  while let Some(path_str) = due.next() {
    let path = PathBuf::from(&path_str);
    if !path.is_file() {
      if let Err(err) = queue.remove(&path_str).await {
        tracing::warn!(path = %path.display(), %err, "cannot dequeue vanished file");
      }
      continue;
    }

    if importer.is_none() {
      match Importer::connect(config).await {
        Ok(connected) => *importer = Some(connected),
        Err(err) => {
          tracing::warn!(%err, "cannot connect importer");
          let error = err.to_string();
          defer_item(config, queue, &path_str, &error).await;
          for rest in due {
            defer_item(config, queue, &rest, &error).await;
          }
          return;
        }
      }
    }

    let Some(active) = importer.as_mut() else {
      continue;
    };
    let result = active.import_file(&path).await;

    match result {
      Ok(FileOutcome::Imported {
        media_id,
        warnings,
      }) => {
        tracing::info!(%media_id, path = %path.display(), "imported");
        for warning in warnings {
          tracing::warn!(%media_id, %warning, "import warning");
        }
        if let Err(err) = queue.remove(&path_str).await {
          tracing::warn!(path = %path.display(), %err, "cannot dequeue imported file");
        }
      }
      Ok(FileOutcome::Duplicate { media_id }) => {
        tracing::info!(%media_id, path = %path.display(), "already imported, removed original");
        if let Err(err) = queue.remove(&path_str).await {
          tracing::warn!(path = %path.display(), %err, "cannot dequeue duplicate file");
        }
      }
      Err(err) => {
        tracing::warn!(path = %path.display(), %err, "import failed");
        if is_infrastructure(&err) {
          *importer = None;
          let error = err.to_string();
          defer_item(config, queue, &path_str, &error).await;
          for rest in due {
            defer_item(config, queue, &rest, &error).await;
          }
          return;
        }
        fail_item(config, queue, &path_str, &err.to_string()).await;
      }
    }
  }
}

async fn fail_item(config: &ImportConfig, queue: &mut Queue, path: &str, error: &str) {
  let previous = match queue.get_state(path).await {
    Ok(state) => state,
    Err(err) => {
      tracing::warn!(%err, "cannot read retry state");
      None
    }
  };
  let attempts = previous.as_ref().map_or(0, |state| state.attempts) + 1;

  if attempts >= config.max_attempts {
    let state = PathState {
      attempts,
      last_error: Some(error.to_string()),
      failed: true,
    };
    if let Err(err) = queue.mark_failed(path, &state).await {
      tracing::warn!(%err, "cannot persist failed import state");
    }
    tracing::error!(path, attempts, error, "giving up on media file");
    return;
  }

  let delay = retry_delay(config.retry_base, config.retry_max, attempts);
  let state = PathState {
    attempts,
    last_error: Some(error.to_string()),
    failed: false,
  };
  if let Err(err) = queue
    .schedule(path, now_ms() + millis(delay), &state)
    .await
  {
    tracing::warn!(%err, "cannot schedule retry");
    return;
  }
  tracing::warn!(
    path,
    attempts,
    delay_secs = delay.as_secs(),
    "import failed; retry scheduled"
  );
}

/// DB/encoder outages are not the file's fault: retry at a steady interval
/// without consuming the content-failure attempt budget.
async fn defer_item(config: &ImportConfig, queue: &mut Queue, path: &str, error: &str) {
  let previous = match queue.get_state(path).await {
    Ok(state) => state.unwrap_or_default(),
    Err(err) => {
      tracing::warn!(%err, "cannot read retry state");
      PathState::default()
    }
  };
  let state = PathState {
    last_error: Some(error.to_string()),
    failed: false,
    ..previous
  };
  if let Err(err) = queue
    .schedule(path, now_ms() + millis(config.retry_base), &state)
    .await
  {
    tracing::warn!(%err, "cannot defer retry");
    return;
  }
  tracing::warn!(
    path,
    delay_secs = config.retry_base.as_secs(),
    error,
    "backend unavailable; retry deferred"
  );
}

fn is_infrastructure(err: &ImportError) -> bool {
  matches!(err, ImportError::Db(_))
}

/// A path under `root` that looks like a complete video file.
fn is_candidate(root: &Path, path: &Path) -> bool {
  let Ok(relative) = path.strip_prefix(root) else {
    return false;
  };
  if relative.as_os_str().is_empty() {
    return false;
  }
  if relative.components().any(|component| {
    component
      .as_os_str()
      .to_str()
      .is_some_and(|name| name.starts_with('.'))
  }) {
    return false;
  }
  let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
    return false;
  };
  let Some(extension) = path.extension().and_then(|extension| extension.to_str()) else {
    return false;
  };
  if !VIDEO_CONTAINER_EXTENSIONS
    .iter()
    .any(|allowed| allowed.eq_ignore_ascii_case(extension))
  {
    return false;
  }
  let lower = name.to_ascii_lowercase();
  let partial = lower.ends_with('~')
    || PARTIAL_MARKERS
      .iter()
      .any(|marker| lower.ends_with(marker) || lower.contains(&format!("{marker}.")));
  !partial
}

fn is_inside(path: &Path, root: &Path) -> bool {
  path
    .canonicalize()
    .is_ok_and(|canonical| canonical.starts_with(root))
}

fn path_string(path: &Path) -> Option<String> {
  path.to_str().map(str::to_owned)
}

fn now_ms() -> i64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map(millis)
    .unwrap_or(0)
}

fn millis(duration: Duration) -> i64 {
  i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
  use super::*;
  use notify::event::{CreateKind, RemoveKind};

  #[test]
  fn filters_extensions_hidden_paths_and_partials() {
    let root = Path::new("/incoming");
    assert!(is_candidate(root, Path::new("/incoming/movie.mkv")));
    assert!(is_candidate(root, Path::new("/incoming/SHOW.MP4")));
    assert!(is_candidate(root, Path::new("/incoming/sub/trailer.mov")));
    assert!(!is_candidate(root, Path::new("/incoming/notes.txt")));
    assert!(!is_candidate(root, Path::new("/incoming/.hidden/movie.mkv")));
    assert!(!is_candidate(root, Path::new("/incoming/.movie.mkv")));
    assert!(!is_candidate(root, Path::new("/incoming/movie.part.mkv")));
    assert!(!is_candidate(root, Path::new("/incoming/movie.tmp.mkv")));
    assert!(!is_candidate(root, Path::new("/incoming/movie.mkv~")));
    assert!(!is_candidate(root, Path::new("/incoming/movie.mkv.part")));
    assert!(!is_candidate(root, Path::new("/elsewhere/movie.mkv")));
    assert!(!is_candidate(root, root));
    // A hidden watch root itself is fine; only hidden entries below it are not.
    assert!(is_candidate(
      Path::new("/tmp/.watch"),
      Path::new("/tmp/.watch/movie.mkv")
    ));
  }

  #[test]
  fn millis_saturates_instead_of_wrapping() {
    assert_eq!(millis(Duration::from_millis(42)), 42);
    assert_eq!(millis(Duration::MAX), i64::MAX);
  }

  /// Requires Redis; skipped unless REDIS_URL is set.
  #[tokio::test]
  async fn events_queue_only_complete_files_and_respect_media_root() {
    let Ok(url) = std::env::var("REDIS_URL") else {
      eprintln!("skipping events_queue_only_complete_files_and_respect_media_root: REDIS_URL is not set");
      return;
    };
    let prefix = format!("dionysus:test:watch:{}", uuid::Uuid::new_v4());
    let mut queue = Queue::with_prefix(&url, &prefix).expect("valid redis url");
    queue.ping().await.expect("redis must be reachable");

    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().canonicalize().expect("canonical root");
    let movie = root.join("movie.mkv");
    std::fs::write(&movie, b"x").expect("write movie");

    let mut config = ImportConfig::from_env();
    config.watch_quiet = Duration::from_secs(5);

    let create = Event {
      kind: EventKind::Create(CreateKind::File),
      paths: vec![movie.clone()],
      attrs: Default::default(),
    };
    enqueue_event(&config, &mut queue, &root, None, &create).await;

    // Inside the quiet window nothing is due.
    assert!(queue.due(now_ms(), 10).await.unwrap().is_empty());
    let later = queue.due(now_ms() + 6_000, 10).await.unwrap();
    assert_eq!(later, vec![movie.display().to_string()]);

    // Remove events are our own import deleting the source: ignore them.
    let remove = Event {
      kind: EventKind::Remove(RemoveKind::File),
      paths: vec![movie.clone()],
      attrs: Default::default(),
    };
    enqueue_event(&config, &mut queue, &root, None, &remove).await;
    assert_eq!(queue.due(now_ms() + 6_000, 10).await.unwrap().len(), 1);

    // Files inside the media root are never queued.
    let ignored = root.join("library.mkv");
    std::fs::write(&ignored, b"x").expect("write library file");
    let inside = Event {
      kind: EventKind::Create(CreateKind::File),
      paths: vec![ignored],
      attrs: Default::default(),
    };
    enqueue_event(&config, &mut queue, &root, Some(&root), &inside).await;
    assert_eq!(queue.due(now_ms() + 6_000, 10).await.unwrap().len(), 1);

    queue.clear().await.unwrap();
  }
}
