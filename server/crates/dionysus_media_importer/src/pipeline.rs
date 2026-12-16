//! Per-file import: probe the original container → move it unchanged into
//! the media library → insert `media` + `media_track` rows in one
//! transaction → enrich with provider metadata.
//! Everything after the commit is best-effort: problems become warnings,
//! never import failures.

use std::io;
use std::path::{Path, PathBuf};

use diesel::prelude::*;
use uuid::Uuid;

use dionysus_db::{
  models::{NewMedia, NewMediaTrack},
  schema,
  types::{media_kind::MediaKind, media_track_type::MediaTrackType},
};
use dionysus_ffprobe::{CodecType, ProbeResult, StreamInfo};

use crate::config::ImportConfig;
use crate::metadata::MetadataStep;

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
  #[error("i/o: {0}")]
  Io(#[from] std::io::Error),
  #[error(transparent)]
  Probe(#[from] dionysus_ffprobe::ProbeError),
  #[error(transparent)]
  Db(#[from] diesel::result::Error),
  #[error(transparent)]
  Scan(#[from] crate::scanner::ScanError),
  #[error("source contains no video track: {0}")]
  NoVideoTrack(PathBuf),
  #[error("cannot move {source_path} to {destination}: {reason}")]
  Move {
    source_path: String,
    destination: String,
    reason: String,
  },
  #[error("source filename is not valid UTF-8: {0}")]
  InvalidFileName(PathBuf),
}

#[derive(Debug)]
pub enum FileOutcome {
  /// Fresh import: rows committed, original deleted (or kept with a warning).
  Imported {
    media_id: Uuid,
    track_count: usize,
    warnings: Vec<String>,
  },
  /// Same content already in the library (`source_hash` hit); the leftover
  /// original was deleted.
  Duplicate { media_id: Uuid },
}

/// Serializable result of a directory scan, served as JSON by `serve`.
#[derive(Debug, Default, serde::Serialize)]
pub struct ScanSummary {
  pub imported: Vec<ImportedEntry>,
  pub duplicates: Vec<String>,
  pub failed: Vec<FailedEntry>,
}

#[derive(Debug, serde::Serialize)]
pub struct ImportedEntry {
  pub path: String,
  pub media_id: Uuid,
  pub track_count: usize,
  pub warnings: Vec<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct FailedEntry {
  pub path: String,
  pub error: String,
}

pub struct Importer {
  conn: PgConnection,
  media_root: PathBuf,
  metadata: MetadataStep,
}

impl Importer {
  pub async fn connect(config: &ImportConfig) -> Result<Self, ImportError> {
    tokio::fs::create_dir_all(&config.media_root).await?;
    Ok(Self {
      conn: dionysus_db::establish_connection(),
      media_root: config.media_root.clone(),
      metadata: MetadataStep::from_env(&config.media_root),
    })
  }

  /// Import every video container under `dir`, one file at a time. A failing
  /// file is recorded in the summary and never aborts the rest of the scan.
  pub async fn import_directory(&mut self, dir: &Path) -> ScanSummary {
    let mut summary = ScanSummary::default();
    let files = match crate::scanner::scan(dir) {
      Ok(files) => files,
      Err(err) => {
        summary.failed.push(FailedEntry {
          path: dir.display().to_string(),
          error: err.to_string(),
        });
        return summary;
      }
    };

    // Never re-import our own library, even when pointed straight at it.
    let media_root = self.media_root.canonicalize().ok();

    for file in files {
      if let Some(root) = &media_root
        && file
          .path
          .canonicalize()
          .ok()
          .is_some_and(|p| p.starts_with(root))
      {
        tracing::debug!(path = %file.path.display(), "skipping file inside media root");
        continue;
      }
      let path_display = file.path.display().to_string();
      match self.import_file(&file.path).await {
        Ok(FileOutcome::Imported {
          media_id,
          track_count,
          warnings,
        }) => {
          tracing::info!(%media_id, track_count, path = %path_display, "imported");
          summary.imported.push(ImportedEntry {
            path: path_display,
            media_id,
            track_count,
            warnings,
          });
        }
        Ok(FileOutcome::Duplicate { media_id }) => {
          tracing::info!(%media_id, path = %path_display, "already imported, removed original");
          summary.duplicates.push(path_display);
        }
        Err(err) => {
          tracing::error!(path = %path_display, %err, "import failed");
          summary.failed.push(FailedEntry {
            path: path_display,
            error: err.to_string(),
          });
        }
      }
    }
    summary
  }

  pub async fn import_file(&mut self, path: &Path) -> Result<FileOutcome, ImportError> {
    let hash = crate::scanner::hash_file(path)?;
    if let Some(media_id) = self.media_id_by_hash(&hash)? {
      // Identical content is already in the library; the leftover original
      // can go — the DB hash keeps future scans deduped either way.
      if let Err(err) = tokio::fs::remove_file(path).await {
        tracing::warn!(path = %path.display(), %err, "duplicate found but original could not be deleted");
      }
      return Ok(FileOutcome::Duplicate { media_id });
    }

    let probe = dionysus_ffprobe::probe(path).await?;
    if probe.video_streams().next().is_none() {
      return Err(ImportError::NoVideoTrack(path.to_path_buf()));
    }
    let source_duration = probe.duration_secs();
    let parsed = crate::parser::parse_file_name(path);

    let media_id = Uuid::new_v4();
    let dir_name = media_id.to_string();
    let out_dir = self.media_root.join(&dir_name);
    let file_name = path
      .file_name()
      .and_then(|name| name.to_str())
      .ok_or_else(|| ImportError::InvalidFileName(path.to_path_buf()))?;
    let extension = path
      .extension()
      .and_then(|extension| extension.to_str())
      .ok_or_else(|| ImportError::InvalidFileName(path.to_path_buf()))?;
    let stored_name = if dir_name.len() + 1 + file_name.len() <= 255 {
      file_name.to_owned()
    } else {
      format!("source.{extension}")
    };
    let storage_path = format!("{dir_name}/{stored_name}");
    let destination = self.media_root.join(&storage_path);
    tokio::fs::create_dir_all(&out_dir).await?;
    let placement = stage_file(path, &destination).await?;

    if let Err(err) = self.insert_media(
      &probe,
      &parsed,
      &hash,
      path,
      media_id,
      source_duration,
      &storage_path,
    ) {
      if let Err(rollback) = rollback_staged_file(path, &destination, placement).await {
        tracing::error!(
          source_path = %path.display(),
          destination = %destination.display(),
          %rollback,
          "failed to restore source after database error"
        );
        return Err(ImportError::Move {
          source_path: path.display().to_string(),
          destination: destination.display().to_string(),
          reason: format!("database insert failed ({err}); restoring source failed ({rollback})"),
        });
      }
      if let Err(cleanup) = tokio::fs::remove_dir_all(&out_dir).await {
        tracing::warn!(dir = %out_dir.display(), %cleanup, "failed to clean up after import error");
      }
      return Err(err);
    }

    let mut warnings = Vec::new();
    if placement == FilePlacement::Copied
      && let Err(err) = tokio::fs::remove_file(path).await
    {
      tracing::warn!(path = %path.display(), %err, "imported, but deleting the original failed");
      warnings.push(format!("original not deleted: {err}"));
    }

    // Metadata is post-commit enrichment: a provider outage or a long
    // image download must not undo a good import.
    match self
      .metadata
      .enrich(&mut self.conn, media_id, &parsed)
      .await
    {
      Ok(metadata_warnings) => warnings.extend(metadata_warnings),
      Err(err) => {
        tracing::warn!(%media_id, %err, "metadata enrichment failed");
        warnings.push(format!("metadata: {err}"));
      }
    }

    Ok(FileOutcome::Imported {
      media_id,
      track_count: probe
        .streams
        .iter()
        .filter(|s| media_track_type(s).is_some())
        .count(),
      warnings,
    })
  }

  /// `media` + `media_track` rows in a single transaction — either the whole
  /// file is in the database, or none of it is.
  fn insert_media(
    &mut self,
    probe: &ProbeResult,
    parsed: &crate::parser::ParsedName,
    hash: &str,
    source: &Path,
    media_id: Uuid,
    source_duration: Option<f64>,
    storage_path: &str,
  ) -> Result<(), ImportError> {
    let kind = if parsed.is_episode() {
      MediaKind::Episode
    } else {
      MediaKind::Movie
    };
    let original_path = source.display().to_string();
    let duration_ms = source_duration.map(|secs| (secs * 1000.0).round() as i64);

    // Blocking Diesel call inside async code: the pipeline imports files
    // sequentially and each transaction is a handful of tiny inserts.
    self
      .conn
      .transaction::<(), diesel::result::Error, _>(|conn| {
        diesel::insert_into(schema::media::table)
          .values(NewMedia {
            id: media_id,
            manifest_path: storage_path,
            kind,
            source_hash: Some(hash),
            duration_ms,
            release_year: parsed.year,
            season_number: parsed.season,
            episode_number: parsed.episode,
            original_path: Some(&original_path),
          })
          .execute(conn)?;

        for track in &probe.streams {
          let Some(track_type) = media_track_type(track) else {
            continue;
          };
          diesel::insert_into(schema::media_track::table)
            .values(NewMediaTrack {
              media_id,
              track_type,
              locale: track.tags.language.as_deref().unwrap_or("und"),
              storage_path,
              track_index: track.index as i32,
              codec: track.codec_name.as_deref(),
              is_default: track.disposition.is_default,
              is_forced: track.disposition.forced,
              channels: track
                .channels
                .and_then(|channels| i16::try_from(channels).ok()),
              width: track.width.and_then(|width| i32::try_from(width).ok()),
              height: track.height.and_then(|height| i32::try_from(height).ok()),
              title: track.tags.title.as_deref(),
            })
            .execute(conn)?;
        }
        Ok(())
      })?;
    Ok(())
  }

  fn media_id_by_hash(&mut self, hash: &str) -> Result<Option<Uuid>, ImportError> {
    use schema::media::dsl as m;
    Ok(
      m::media
        .select(m::id)
        .filter(m::source_hash.eq(hash))
        .first::<Uuid>(&mut self.conn)
        .optional()?,
    )
  }
}

fn media_track_type(track: &StreamInfo) -> Option<MediaTrackType> {
  match &track.codec_type {
    CodecType::Video if !track.disposition.attached_pic => Some(MediaTrackType::Video),
    CodecType::Audio => Some(MediaTrackType::Audio),
    CodecType::Subtitle => Some(MediaTrackType::Subtitles),
    _ => None,
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FilePlacement {
  Renamed,
  Copied,
}

async fn stage_file(source: &Path, destination: &Path) -> Result<FilePlacement, ImportError> {
  match tokio::fs::rename(source, destination).await {
    Ok(()) => Ok(FilePlacement::Renamed),
    Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {
      match tokio::fs::copy(source, destination).await {
        Ok(_) => Ok(FilePlacement::Copied),
        Err(copy_error) => {
          if let Err(cleanup) = tokio::fs::remove_file(destination).await {
            tracing::warn!(
              path = %destination.display(),
              %cleanup,
              "failed to clean up partial file copy"
            );
          }
          Err(ImportError::Move {
            source_path: source.display().to_string(),
            destination: destination.display().to_string(),
            reason: copy_error.to_string(),
          })
        }
      }
    }
    Err(error) => Err(ImportError::Move {
      source_path: source.display().to_string(),
      destination: destination.display().to_string(),
      reason: error.to_string(),
    }),
  }
}

async fn rollback_staged_file(
  source: &Path,
  destination: &Path,
  placement: FilePlacement,
) -> io::Result<()> {
  match placement {
    FilePlacement::Renamed => tokio::fs::rename(destination, source).await,
    FilePlacement::Copied => tokio::fs::remove_file(destination).await,
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dionysus_db::models::{Media, MediaTrack};

  #[tokio::test]
  async fn staging_preserves_source_bytes() {
    let dir = tempfile::tempdir().expect("temp dir");
    let source = dir.path().join("source.mkv");
    let destination = dir.path().join("library").join("source.mkv");
    let content = b"container bytes stay unchanged";
    std::fs::write(&source, content).expect("write source");
    std::fs::create_dir_all(destination.parent().unwrap()).expect("destination dir");

    let placement = stage_file(&source, &destination)
      .await
      .expect("stage source");
    assert_eq!(tokio::fs::read(&destination).await.unwrap(), content);

    match placement {
      FilePlacement::Renamed => assert!(!source.exists()),
      FilePlacement::Copied => assert!(source.exists()),
    }
    rollback_staged_file(&source, &destination, placement)
      .await
      .expect("restore staged source");
    assert_eq!(tokio::fs::read(&source).await.unwrap(), content);
  }

  /// Requires a migrated database (CI provides one); skipped locally when
  /// DATABASE_URL is unset.
  #[test]
  fn inserts_media_and_tracks_roundtrip() {
    if std::env::var("DATABASE_URL").is_err() {
      eprintln!("skipping inserts_media_and_tracks_roundtrip: DATABASE_URL is not set");
      return;
    }
    let mut conn = dionysus_db::establish_connection();
    dionysus_db::run_migrations(&mut conn).expect("migrations must run");

    let media_id = Uuid::new_v4();
    let test_hash = format!("test-hash-{media_id}");
    diesel::insert_into(schema::media::table)
      .values(NewMedia {
        id: media_id,
        manifest_path: "test-media/video-0.mkv",
        kind: MediaKind::Episode,
        source_hash: Some(&test_hash),
        duration_ms: Some(6_000),
        release_year: Some(2024),
        season_number: Some(2),
        episode_number: Some(5),
        original_path: Some("/imports/Test.Show.S02E05.mkv"),
      })
      .execute(&mut conn)
      .expect("insert media");
    diesel::insert_into(schema::media_track::table)
      .values(NewMediaTrack {
        media_id,
        track_type: MediaTrackType::Audio,
        locale: "spa",
        storage_path: "test-media/audio-0.mka",
        track_index: 2,
        codec: Some("aac"),
        is_default: false,
        is_forced: false,
        channels: Some(2),
        width: None,
        height: None,
        title: Some("Commentary"),
      })
      .execute(&mut conn)
      .expect("insert track");

    let media: Media = schema::media::table
      .find(media_id)
      .first(&mut conn)
      .expect("media row");
    assert_eq!(media.kind, MediaKind::Episode);
    assert_eq!(media.release_year, Some(2024));
    assert_eq!(
      (media.season_number, media.episode_number),
      (Some(2), Some(5))
    );
    assert_eq!(media.source_hash.as_deref(), Some(test_hash.as_str()));
    assert_eq!(media.duration_ms, Some(6_000));

    let tracks = MediaTrack::belonging_to(&media)
      .load::<MediaTrack>(&mut conn)
      .expect("track rows");
    assert_eq!(tracks.len(), 1);
    let track = &tracks[0];
    assert_eq!(track.track_type, MediaTrackType::Audio);
    assert_eq!(track.locale, "spa");
    assert_eq!(track.storage_path, "test-media/audio-0.mka");
    assert_eq!(track.track_index, 2);
    assert_eq!(track.codec.as_deref(), Some("aac"));
    assert!(!track.is_default && !track.is_forced);
    assert_eq!(track.channels, Some(2));
    assert_eq!(track.title.as_deref(), Some("Commentary"));

    // Cleanup (cascade-checks the FK while we're at it).
    diesel::delete(schema::media::table.find(media_id))
      .execute(&mut conn)
      .expect("cleanup");
  }
}
