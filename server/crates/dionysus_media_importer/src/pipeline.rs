//! Per-file import: hash → copy into the media library → insert `media` +
//! one `media_track` row in one transaction → enrich with provider metadata.
//! No encoder, no transcoding, no segment generation: the source file is the
//! playable file.
use std::path::{Path, PathBuf};

use diesel::prelude::*;
use uuid::Uuid;

use dionysus_db::{
  models::{NewMedia, NewMediaTrack},
  schema,
  types::{media_kind::MediaKind, media_track_type::MediaTrackType},
};

use crate::config::ImportConfig;
use crate::metadata::MetadataStep;

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
  #[error("i/o: {0}")]
  Io(#[from] std::io::Error),
  #[error("media not found: {0}")]
  MediaNotFound(Uuid),
  #[error("metadata: {0}")]
  Metadata(String),
  #[error(transparent)]
  Scan(#[from] crate::scanner::ScanError),
  #[error("db: {0}")]
  Db(#[from] diesel::result::Error),
}

#[derive(Debug)]
pub enum FileOutcome {
  /// Fresh import: rows committed, copy placed in the library.
  Imported {
    media_id: Uuid,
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
  pub warnings: Vec<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct FailedEntry {
  pub path: String,
  pub error: String,
}

pub struct Importer {
  conn: PgConnection,
  config: ImportConfig,
  media_root: PathBuf,
  metadata: MetadataStep,
}

impl Importer {
  pub async fn connect(config: &ImportConfig) -> Result<Self, ImportError> {
    tokio::fs::create_dir_all(&config.media_root).await?;
    Ok(Self {
      conn: dionysus_db::establish_connection(),
      config: config.clone(),
      media_root: config.media_root.clone(),
      metadata: MetadataStep::from_env(&config.media_root),
    })
  }

  /// Re-run metadata enrichment for an already imported row.
  pub async fn enrich_existing(&mut self, media_id: Uuid) -> Result<Vec<String>, ImportError> {
    let original_path: String = schema::media::table
      .find(media_id)
      .select(schema::media::original_path)
      .first(&mut self.conn)
      .optional()?
      .flatten()
      .ok_or(ImportError::MediaNotFound(media_id))?;
    let parsed = crate::parser::parse_file_name(Path::new(&original_path));

    let image_count: i64 = schema::media_images::table
      .filter(schema::media_images::media_id.eq(media_id))
      .count()
      .get_result(&mut self.conn)?;

    self
      .metadata
      .enrich(&mut self.conn, media_id, &parsed, image_count == 0)
      .await
      .map_err(ImportError::Metadata)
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
        Ok(FileOutcome::Imported { media_id, warnings }) => {
          tracing::info!(%media_id, path = %path_display, "imported");
          summary.imported.push(ImportedEntry {
            path: path_display,
            media_id,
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

    let parsed = crate::parser::parse_file_name(path);

    let media_id = Uuid::new_v4();
    tracing::info!(
      %media_id,
      path = %path.display(),
      parsed_title = %parsed.title,
      parsed_year = ?parsed.year,
      parsed_imdb_id = ?parsed.imdb_id,
      season = ?parsed.season,
      episode = ?parsed.episode,
      "parsed media filename"
    );
    let dir_name = media_id.to_string();
    let out_dir = self.media_root.join(&dir_name);
    tokio::fs::create_dir_all(&out_dir).await?;

    // Copy the source file into the library. It is the playable file: no
    // splitting, no transcoding, no segments.
    let ext = path
      .extension()
      .and_then(|e| e.to_str())
      .unwrap_or("mkv");
    let file_name = format!("original.{ext}");
    let dest = out_dir.join(&file_name);
    if let Err(err) = tokio::fs::copy(path, &dest).await {
      // Leave nothing half-imported on disk.
      if let Err(cleanup) = tokio::fs::remove_dir_all(&out_dir).await {
        tracing::warn!(dir = %out_dir.display(), %cleanup, "failed to clean up after import error");
      }
      return Err(ImportError::Io(err));
    }

    self.insert_media(&parsed, &hash, path, media_id)?;

    // Metadata is post-commit enrichment: a provider outage or a long
    // image download must not undo a good import.
    let mut warnings = Vec::new();
    match self.metadata.enrich(&mut self.conn, media_id, &parsed, true).await {
      Ok(metadata_warnings) => warnings.extend(metadata_warnings),
      Err(err) => {
        tracing::warn!(%media_id, %err, "metadata enrichment failed");
        warnings.push(format!("metadata: {err}"));
      }
    }

    Ok(FileOutcome::Imported {
      media_id,
      warnings,
    })
  }

  /// `media` + one `media_track` row in a single transaction — either the
  /// whole file is in the database, or none of it is.
  fn insert_media(
    &mut self,
    parsed: &crate::parser::ParsedName,
    hash: &str,
    source: &Path,
    media_id: Uuid,
  ) -> Result<(), ImportError> {
    let dir_name = media_id.to_string();
    let file_name = source
      .file_name()
      .and_then(|n| n.to_str())
      .unwrap_or("original");
    let storage_path = format!("{dir_name}/{file_name}");
    let manifest_path = storage_path.clone();

    let kind = if parsed.is_episode() {
      MediaKind::Episode
    } else {
      MediaKind::Movie
    };
    let original_path = source.display().to_string();

    // Blocking Diesel call inside async code: the pipeline imports files
    // sequentially and each transaction is a handful of tiny inserts.
    self
      .conn
      .transaction::<(), diesel::result::Error, _>(|conn| {
        diesel::insert_into(schema::media::table)
          .values(NewMedia {
            id: media_id,
            manifest_path: &manifest_path,
            kind,
            source_hash: Some(hash),
            duration_ms: None,
            release_year: parsed.year,
            season_number: parsed.season,
            episode_number: parsed.episode,
            original_path: Some(&original_path),
          })
          .execute(conn)?;

        diesel::insert_into(schema::media_track::table)
          .values(NewMediaTrack {
            media_id,
            track_type: MediaTrackType::Video,
            locale: "und",
            storage_path: &storage_path,
            track_index: 0,
            codec: None,
            is_default: true,
            is_forced: false,
            channels: None,
            width: None,
            height: None,
            title: None,
          })
          .execute(conn)?;
        Ok(())
      })?;
    Ok(())
  }

  fn media_id_by_hash(&mut self, hash: &str) -> Result<Option<Uuid>, ImportError> {
    use schema::media::dsl as m;
    Ok(m::media
      .select(m::id)
      .filter(m::source_hash.eq(hash))
      .first::<Uuid>(&mut self.conn)
      .optional()?)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use dionysus_db::models::{Media, MediaTrack};

  /// Requires a migrated database (CI provides one); skipped locally when
  /// DATABASE_URL is unset.
  #[test]
  fn inserts_media_and_track_roundtrip() {
    if std::env::var("DATABASE_URL").is_err() {
      eprintln!("skipping inserts_media_and_track_roundtrip: DATABASE_URL is not set");
      return;
    }
    let mut conn = dionysus_db::establish_connection();
    dionysus_db::run_migrations(&mut conn).expect("migrations must run");

    let media_id = Uuid::new_v4();
    let test_hash = format!("test-hash-{media_id}");
    diesel::insert_into(schema::media::table)
      .values(NewMedia {
        id: media_id,
        manifest_path: "test-media/original.mkv",
        kind: MediaKind::Episode,
        source_hash: Some(&test_hash),
        duration_ms: None,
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
        track_type: MediaTrackType::Video,
        locale: "und",
        storage_path: "test-media/original.mkv",
        track_index: 0,
        codec: None,
        is_default: true,
        is_forced: false,
        channels: None,
        width: None,
        height: None,
        title: None,
      })
      .execute(&mut conn)
      .expect("insert track");

    let media: Media = schema::media::table
      .find(media_id)
      .first(&mut conn)
      .expect("media row");
    assert_eq!(media.kind, MediaKind::Episode);
    assert_eq!(media.release_year, Some(2024));
    assert_eq!((media.season_number, media.episode_number), (Some(2), Some(5)));
    assert_eq!(media.source_hash.as_deref(), Some(test_hash.as_str()));
    assert_eq!(media.duration_ms, None);

    let tracks = MediaTrack::belonging_to(&media)
      .load::<MediaTrack>(&mut conn)
      .expect("track rows");
    assert_eq!(tracks.len(), 1);
    let track = &tracks[0];
    assert_eq!(track.track_type, MediaTrackType::Video);
    assert_eq!(track.locale, "und");
    assert_eq!(track.storage_path, "test-media/original.mkv");
    assert_eq!(track.track_index, 0);
    assert_eq!(track.codec, None);
    assert!(track.is_default && !track.is_forced);

    // Cleanup (cascade-checks the FK while we're at it).
    diesel::delete(schema::media::table.find(media_id))
      .execute(&mut conn)
      .expect("cleanup");
  }
}
