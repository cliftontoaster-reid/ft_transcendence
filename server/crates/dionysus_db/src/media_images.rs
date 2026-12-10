//! Stored artwork lookup and browser-facing URL composition.
//!
//! Importer writes images as `{media_id}/images/{kind}-{n}.{ext}` under
//! `MEDIA_ROOT`. The media server serves that relative path, so services only
//! need the storage path from the database plus the public media origin.

use std::path::{Component, Path};

use diesel::prelude::*;
use uuid::Uuid;

#[derive(QueryableByName, Debug, Clone)]
pub struct StoredImagePath {
  #[diesel(sql_type = diesel::sql_types::Varchar)]
  pub storage_path: String,
}

/// Prefer the requested locale, then its base language, then English, then
/// the undetermined fallback used for filename-derived titles.
pub fn poster_storage_path(
  conn: &mut PgConnection,
  media_id: Uuid,
  locale: &str,
) -> QueryResult<Option<String>> {
  let rows = diesel::sql_query(
    r#"
    SELECT storage_path
    FROM media_images
    WHERE media_id = $1 AND type = 'poster'
    ORDER BY
      (locale = $2) DESC,
      (locale = split_part($2, '-', 1)) DESC,
      (locale = 'en') DESC,
      (locale = 'und') DESC,
      id
    LIMIT 1
    "#,
  )
  .bind::<diesel::sql_types::Uuid, _>(media_id)
  .bind::<diesel::sql_types::Varchar, _>(locale)
  .load::<StoredImagePath>(conn)?;

  Ok(rows.into_iter().next().map(|row| row.storage_path))
}

/// Turn a trusted `media_images.storage_path` into a browser-facing URL.
/// Returns `None` for anything that is not exactly
/// `{uuid}/images/{safe-file-name}`, so a bad row can never become a path
/// traversal in the media server route.
pub fn image_url(base: &str, storage_path: &str) -> Option<String> {
  let components: Vec<_> = Path::new(storage_path).components().collect();
  if components.len() != 3
    || components
      .iter()
      .any(|component| !matches!(component, Component::Normal(_)))
  {
    return None;
  }

  let media_id = components[0].as_os_str().to_str()?;
  if Uuid::parse_str(media_id).is_err() {
    return None;
  }
  let images = components[1].as_os_str().to_str()?;
  if images != "images" {
    return None;
  }
  let file = components[2].as_os_str().to_str()?;
  if file.is_empty()
    || !file
      .chars()
      .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
  {
    return None;
  }

  Some(format!(
    "{}/media/{media_id}/images/{file}",
    base.trim_end_matches('/')
  ))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn image_url_uses_the_public_media_origin() {
    let id = Uuid::new_v4();
    let path = format!("{id}/images/poster-1.jpg");
    assert_eq!(
      image_url("http://localhost:8001/", &path),
      Some(format!("http://localhost:8001/media/{id}/images/poster-1.jpg"))
    );
  }

  #[test]
  fn image_url_rejects_traversal_and_unexpected_layout() {
    let id = Uuid::new_v4();
    assert_eq!(image_url("http://localhost:8001", "../etc/passwd"), None);
    assert_eq!(
      image_url("http://localhost:8001", &format!("{id}/video-0.mkv")),
      None
    );
    assert_eq!(
      image_url("http://localhost:8001", &format!("{id}/images/poster-1.png?x")),
      None
    );
  }
}
