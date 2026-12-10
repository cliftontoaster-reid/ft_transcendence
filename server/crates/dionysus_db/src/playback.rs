use diesel::{PgConnection, prelude::*};
use uuid::Uuid;

use crate::{
  schema::{media, media_track, media_translations},
  types::media_track_type::MediaTrackType,
};

/// Everything the playback service needs about one media id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaybackRecord {
  pub media_id: Uuid,
  pub duration_ms: Option<i64>,
  pub title: String,
  pub has_video: bool,
}

/// Runtime of a media row in milliseconds, or `None` when the row is missing
/// or its duration is unknown.
pub fn media_duration(conn: &mut PgConnection, media_id: Uuid) -> QueryResult<Option<i64>> {
  media::table
    .find(media_id)
    .select(media::duration_ms)
    .first::<Option<i64>>(conn)
    .optional()
    .map(Option::flatten)
}

/// Resolve a media id to the fields needed to build a playback response.
///
/// Returns `Ok(None)` when the media row does not exist; a row without a
/// video track is returned with `has_video == false` so the caller can choose
/// the appropriate protocol error.
pub fn find_playback(
  conn: &mut PgConnection,
  media_id: Uuid,
  locale: &str,
) -> QueryResult<Option<PlaybackRecord>> {
  let duration_ms: Option<Option<i64>> = media::table
    .find(media_id)
    .select(media::duration_ms)
    .first(conn)
    .optional()?;
  let Some(duration_ms) = duration_ms else {
    return Ok(None);
  };

  let has_video = diesel::select(diesel::dsl::exists(
    media_track::table
      .filter(media_track::media_id.eq(media_id))
      .filter(media_track::track_type.eq(MediaTrackType::Video)),
  ))
  .get_result::<bool>(conn)?;

  let translations: Vec<(String, String)> = media_translations::table
    .filter(media_translations::media_id.eq(media_id))
    .select((media_translations::locale, media_translations::title))
    .load(conn)?;

  Ok(Some(PlaybackRecord {
    media_id,
    duration_ms,
    title: pick_title(&translations, locale),
    has_video,
  }))
}

/// Prefer the exact locale, then its base language, then English, then any
/// translation. Empty when the media has no translations yet.
fn pick_title(translations: &[(String, String)], locale: &str) -> String {
  let base = locale
    .split(['-', '_'])
    .next()
    .unwrap_or(locale)
    .to_ascii_lowercase();
  let locale = locale.to_ascii_lowercase();

  let non_empty: Vec<&(String, String)> = translations
    .iter()
    .filter(|(_, title)| !title.trim().is_empty())
    .collect();

  non_empty
    .iter()
    .find(|(candidate, _)| *candidate == locale)
    .or_else(|| non_empty.iter().find(|(candidate, _)| *candidate == base))
    .or_else(|| non_empty.iter().find(|(candidate, _)| candidate.starts_with("en")))
    .or_else(|| non_empty.first())
    .map(|(_, title)| title.clone())
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
  use super::pick_title;

  fn translations() -> Vec<(String, String)> {
    vec![
      ("fr".to_string(), "Le Film".to_string()),
      ("en-US".to_string(), "The Movie".to_string()),
    ]
  }

  #[test]
  fn exact_locale_wins() {
    let rows = translations();
    assert_eq!(pick_title(&rows, "fr"), "Le Film");
    assert_eq!(pick_title(&rows, "en-US"), "The Movie");
  }

  #[test]
  fn base_language_and_english_fallbacks() {
    let rows = translations();
    assert_eq!(pick_title(&rows, "fr-CA"), "Le Film");
    assert_eq!(pick_title(&rows, "en-GB"), "The Movie");
  }

  #[test]
  fn english_then_first_translation_are_the_fallbacks() {
    let rows = translations();
    assert_eq!(pick_title(&rows, "de"), "The Movie");
    let no_english = vec![
      ("fr".to_string(), "Le Film".to_string()),
      ("de".to_string(), "Der Film".to_string()),
    ];
    assert_eq!(pick_title(&no_english, "es"), "Le Film");
    assert_eq!(pick_title(&[], "en"), "");
  }

  #[test]
  fn empty_title_entries_are_ignored() {
    let rows = vec![
      ("en".to_string(), "".to_string()),
      ("und".to_string(), "The Lego Movie 2".to_string()),
    ];
    assert_eq!(pick_title(&rows, "en"), "The Lego Movie 2");
  }
}
