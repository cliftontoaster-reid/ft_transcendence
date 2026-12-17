//! Read-only catalog queries for browsing imported media.

use diesel::prelude::*;
use diesel::sql_types::{BigInt, Int2, Int8, Nullable, Text, Uuid as SqlUuid};
use uuid::Uuid;

#[derive(QueryableByName, Debug, Clone)]
pub struct MediaCardRow {
  #[diesel(sql_type = SqlUuid)]
  pub id: Uuid,
  #[diesel(sql_type = Text)]
  pub title: String,
  #[diesel(sql_type = Nullable<Int2>)]
  pub release_year: Option<i16>,
  #[diesel(sql_type = Text)]
  pub kind: String,
  #[diesel(sql_type = Nullable<Text>)]
  pub poster_path: Option<String>,
  #[diesel(sql_type = Nullable<Int8>)]
  pub duration_ms: Option<i64>,
}

const CARD_SELECT: &str = r#"
SELECT
  m.id AS id,
  COALESCE((
    SELECT t.title
    FROM media_translations t
    WHERE t.media_id = m.id
    ORDER BY (t.title <> '') DESC, (t.locale = $1) DESC, (t.locale = 'en') DESC, t.locale
    LIMIT 1
  ), (
    SELECT t.title
    FROM media_translations t
    WHERE t.media_id = m.id
    ORDER BY (t.title <> '') DESC, (t.locale = 'en') DESC, t.locale
    LIMIT 1
  ), '') AS title,
  m.release_year AS release_year,
  m.kind::text AS kind,
  (
    SELECT i.storage_path
    FROM media_images i
    WHERE i.media_id = m.id
      AND i.type IN ('poster', 'thumbnail', 'backdrop', 'still')
    ORDER BY
      CASE i.type::text
        WHEN 'poster' THEN 0
        WHEN 'thumbnail' THEN 1
        WHEN 'backdrop' THEN 2
        WHEN 'still' THEN 3
        ELSE 4
      END,
      (i.locale = $1) DESC,
      (i.locale = 'en') DESC,
      i.id
    LIMIT 1
  ) AS poster_path,
  m.duration_ms AS duration_ms
FROM media m
"#;

pub fn list_media(
  conn: &mut PgConnection,
  locale: &str,
  limit: i64,
  offset: i64,
) -> QueryResult<Vec<MediaCardRow>> {
  let query = format!(
    "{CARD_SELECT}
     WHERE EXISTS (SELECT 1 FROM media_track mt WHERE mt.media_id = m.id AND mt.track_type = 'video')
     ORDER BY m.id DESC
     LIMIT $2 OFFSET $3"
  );
  diesel::sql_query(query)
    .bind::<Text, _>(locale)
    .bind::<BigInt, _>(limit)
    .bind::<BigInt, _>(offset)
    .load(conn)
}

pub fn search_media(
  conn: &mut PgConnection,
  locale: &str,
  query_text: &str,
  limit: i64,
) -> QueryResult<Vec<MediaCardRow>> {
  let query = format!(
    "{CARD_SELECT}
     WHERE EXISTS (SELECT 1 FROM media_track mt WHERE mt.media_id = m.id AND mt.track_type = 'video')
       AND EXISTS (
         SELECT 1 FROM media_translations t
         WHERE t.media_id = m.id
           AND t.title ILIKE ('%' || $2 || '%')
       )
     ORDER BY
       (SELECT MIN(CASE WHEN t.title ILIKE ($2 || '%') THEN 0 WHEN t.title ILIKE ('%' || $2 || '%') THEN 1 ELSE 2 END)
        FROM media_translations t WHERE t.media_id = m.id) ASC,
       m.release_year DESC NULLS LAST,
       m.id DESC
     LIMIT $3"
  );
  diesel::sql_query(query)
    .bind::<Text, _>(locale)
    .bind::<Text, _>(query_text)
    .bind::<BigInt, _>(limit)
    .load(conn)
}

pub fn get_media(
  conn: &mut PgConnection,
  locale: &str,
  media_id: Uuid,
) -> QueryResult<Option<MediaCardRow>> {
  let query = format!(
    "{CARD_SELECT}
     WHERE m.id = $2
     LIMIT 1"
  );
  diesel::sql_query(query)
    .bind::<Text, _>(locale)
    .bind::<SqlUuid, _>(media_id)
    .load(conn)
    .map(|mut rows: Vec<MediaCardRow>| rows.pop())
}

pub fn get_media_by_ids(
  conn: &mut PgConnection,
  locale: &str,
  media_ids: &[Uuid],
) -> QueryResult<Vec<MediaCardRow>> {
  if media_ids.is_empty() {
    return Ok(Vec::new());
  }
  // Use ANY($2) for ids
  let query = format!(
    "{CARD_SELECT}
     WHERE m.id = ANY($2)"
  );
  diesel::sql_query(query)
    .bind::<Text, _>(locale)
    .bind::<diesel::sql_types::Array<SqlUuid>, _>(media_ids.to_vec())
    .load(conn)
}

/// Resolve a stored image path for a media id (poster preferred).
pub fn get_poster_path(
  conn: &mut PgConnection,
  locale: &str,
  media_id: Uuid,
) -> QueryResult<Option<String>> {
  #[derive(QueryableByName)]
  struct Row {
    #[diesel(sql_type = Text)]
    storage_path: String,
  }
  let rows: Vec<Row> = diesel::sql_query(
    r#"
    SELECT i.storage_path AS storage_path
    FROM media_images i
    WHERE i.media_id = $2
      AND i.type IN ('poster', 'thumbnail', 'backdrop', 'still')
    ORDER BY
      CASE i.type::text
        WHEN 'poster' THEN 0
        WHEN 'thumbnail' THEN 1
        WHEN 'backdrop' THEN 2
        WHEN 'still' THEN 3
        ELSE 4
      END,
      (i.locale = $1) DESC,
      (i.locale = 'en') DESC,
      i.id
    LIMIT 1
    "#,
  )
  .bind::<Text, _>(locale)
  .bind::<SqlUuid, _>(media_id)
  .load(conn)?;
  Ok(rows.into_iter().next().map(|r| r.storage_path))
}
