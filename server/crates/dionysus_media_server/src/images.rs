use rocket::fs::NamedFile;
use rocket::http::Status;
use rocket::State;
use uuid::Uuid;

use crate::config::AppConfig;

fn safe_file_name(file: &str) -> bool {
  !file.is_empty()
    && !file.contains('/')
    && !file.contains('\\')
    && file
      .chars()
      .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// `GET {base}/media/{media_id}/images/{file}`
///
/// Artwork is stored beside the split tracks as `{media_id}/images/{file}`.
/// The id and file name are both constrained and the resolved path must stay
/// under `MEDIA_ROOT`, so a database row cannot turn this into a traversal.
#[rocket::get("/media/<media_id>/images/<file>")]
pub async fn image(
  media_id: &str,
  file: &str,
  config: &State<AppConfig>,
) -> Result<NamedFile, Status> {
  let id = Uuid::parse_str(media_id).map_err(|_| Status::BadRequest)?;
  if !safe_file_name(file) {
    return Err(Status::BadRequest);
  }

  let root = config.media_root.canonicalize().map_err(|_| Status::NotFound)?;
  let path = config
    .media_root
    .join(id.to_string())
    .join("images")
    .join(file)
    .canonicalize()
    .map_err(|_| Status::NotFound)?;

  if !path.starts_with(root) {
    return Err(Status::BadRequest);
  }

  NamedFile::open(path).await.map_err(|_| Status::NotFound)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn file_names_are_constrained() {
    assert!(safe_file_name("poster-1.jpg"));
    assert!(!safe_file_name("../secret.jpg"));
    assert!(!safe_file_name("poster.jpg?token=1"));
  }
}
