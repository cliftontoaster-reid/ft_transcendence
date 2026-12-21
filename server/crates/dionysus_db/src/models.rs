use crate::{
  schema::{
    genre, media, media_credit, media_external_ids, media_genre, media_images, media_rating,
    media_track, media_translations, metadata_source, my_list, oidc_identities, permissions,
    person, person_external_ids, recommendation, recommendation_event, role_permissions, roles,
    sessions, user_friend_requests, user_friends, user_roles, users, viewer_profiles,
    watch_history, watch_progress,
  },
  types::{
    media_image_type::MediaImageType, media_kind::MediaKind, media_track_type::MediaTrackType,
    tsvector::TsVector,
  },
};
use chrono::{DateTime, NaiveDate, Utc};
use diesel::prelude::*;
use pgvector::Vector as PgVector;
use uuid::Uuid;

// --- OIDC identities ---
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(User))]
#[diesel(table_name = oidc_identities)]
pub struct OidcIdentity {
  pub id: Uuid,
  pub user_id: Uuid,
  pub issuer: String,
  pub subject: String,
  pub email: Option<String>,
  pub created_at: DateTime<Utc>,
  pub updated_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = oidc_identities)]
pub struct NewOidcIdentity<'a> {
  pub user_id: Uuid,
  pub issuer: &'a str,
  pub subject: &'a str,
  pub email: Option<&'a str>,
}

// --- Roles and permissions ---
#[derive(Queryable, Selectable, Identifiable, Debug)]
#[diesel(table_name = roles)]
pub struct Role {
  pub id: Uuid,
  pub name: String,
  pub description: Option<String>,
  pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = roles)]
pub struct NewRole<'a> {
  pub name: &'a str,
  pub description: Option<&'a str>,
}

#[derive(Queryable, Selectable, Identifiable, Debug)]
#[diesel(table_name = permissions)]
pub struct Permission {
  pub id: Uuid,
  pub name: String,
  pub description: Option<String>,
  pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = permissions)]
pub struct NewPermission<'a> {
  pub name: &'a str,
  pub description: Option<&'a str>,
}

#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(primary_key(user_id, role_id))]
#[diesel(belongs_to(User))]
#[diesel(belongs_to(Role))]
#[diesel(table_name = user_roles)]
pub struct UserRole {
  pub user_id: Uuid,
  pub role_id: Uuid,
  pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = user_roles)]
pub struct NewUserRole {
  pub user_id: Uuid,
  pub role_id: Uuid,
}

#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(primary_key(role_id, permission_id))]
#[diesel(belongs_to(Role))]
#[diesel(belongs_to(Permission))]
#[diesel(table_name = role_permissions)]
pub struct RolePermission {
  pub role_id: Uuid,
  pub permission_id: Uuid,
  pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = role_permissions)]
pub struct NewRolePermission {
  pub role_id: Uuid,
  pub permission_id: Uuid,
}

// --- Users ---
#[derive(Queryable, Selectable, Identifiable, Debug)]
#[diesel(table_name = users)]
pub struct User {
  pub id: Uuid,
  pub display_name: String,
  pub email: Option<String>,
  pub avatar_url: Option<String>,
  pub banner_url: Option<String>,
  pub created_at: DateTime<Utc>,
  pub updated_at: DateTime<Utc>,
  pub disabled: bool,
  pub username: Option<String>,
  pub bio: Option<String>,
  pub age_bracket: Option<i32>,
}

#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct NewUser<'a> {
  pub display_name: &'a str,
  pub email: Option<&'a str>,
  pub avatar_url: Option<&'a str>,
  pub username: Option<&'a str>,
  pub bio: Option<&'a str>,
  pub age_bracket: Option<i32>,
}

#[derive(Default)]
pub struct UserProfileChanges<'a> {
  pub username: Option<&'a str>,
  pub display_name: Option<&'a str>,
  pub bio: Option<&'a str>,
  pub avatar_url: Option<&'a str>,
  pub banner_url: Option<&'a str>,
  pub age_bracket: Option<i32>,
}

#[derive(Queryable, Selectable, Identifiable, Debug)]
#[diesel(primary_key(user_id, friend_id))]
#[diesel(table_name = user_friends)]
pub struct UserFriend {
  pub user_id: Uuid,
  pub friend_id: Uuid,
  pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = user_friends)]
pub struct NewUserFriend {
  pub user_id: Uuid,
  pub friend_id: Uuid,
}

#[derive(Queryable, Selectable, Identifiable, Debug)]
#[diesel(primary_key(sender_id, recipient_id))]
#[diesel(table_name = user_friend_requests)]
pub struct UserFriendRequest {
  pub sender_id: Uuid,
  pub recipient_id: Uuid,
  pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = user_friend_requests)]
pub struct NewUserFriendRequest {
  pub sender_id: Uuid,
  pub recipient_id: Uuid,
}

// --- Viewer profiles ---
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(User))]
#[diesel(table_name = viewer_profiles)]
pub struct ViewerProfile {
  pub id: Uuid,
  pub user_id: Uuid,
  pub display_name: String,
  pub avatar_url: Option<String>,
  pub is_default: bool,
  pub created_at: DateTime<Utc>,
  pub updated_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = viewer_profiles)]
pub struct NewViewerProfile<'a> {
  pub user_id: Uuid,
  pub display_name: &'a str,
  pub avatar_url: Option<&'a str>,
  pub is_default: bool,
}

// --- Sessions ---
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(User))]
#[diesel(belongs_to(ViewerProfile, foreign_key = active_profile_id))]
#[diesel(table_name = sessions)]
pub struct Session {
  pub id: Uuid,
  pub user_id: Uuid,
  pub active_profile_id: Option<Uuid>,
  pub jti: Uuid,
  pub issued_at: DateTime<Utc>,
  pub expires_at: DateTime<Utc>,
  pub last_seen_at: DateTime<Utc>,
  pub revoked_at: Option<DateTime<Utc>>,
  pub user_agent: Option<String>,
  pub ip_address: Option<String>,
}

#[derive(Insertable)]
#[diesel(table_name = sessions)]
pub struct NewSession<'a> {
  pub user_id: Uuid,
  pub active_profile_id: Option<Uuid>,
  pub jti: Uuid,
  pub expires_at: DateTime<Utc>,
  pub user_agent: Option<&'a str>,
  pub ip_address: Option<&'a str>,
}

// --- Watch state ---
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(primary_key(profile_id, media_id))]
#[diesel(belongs_to(ViewerProfile, foreign_key = profile_id))]
#[diesel(belongs_to(Media))]
#[diesel(table_name = watch_progress)]
pub struct WatchProgress {
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub position_ms: i64,
  pub duration_ms: Option<i64>,
  pub completed: bool,
  pub updated_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = watch_progress)]
pub struct NewWatchProgress {
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub position_ms: i64,
  pub duration_ms: Option<i64>,
  pub completed: bool,
}

#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(ViewerProfile, foreign_key = profile_id))]
#[diesel(belongs_to(Media))]
#[diesel(table_name = watch_history)]
pub struct WatchHistory {
  pub id: Uuid,
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub started_at: DateTime<Utc>,
  pub watched_at: DateTime<Utc>,
  pub position_ms: i64,
  pub duration_ms: Option<i64>,
}

#[derive(Insertable)]
#[diesel(table_name = watch_history)]
pub struct NewWatchHistory {
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub position_ms: i64,
  pub duration_ms: Option<i64>,
}

// --- My List ---
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(primary_key(profile_id, media_id))]
#[diesel(belongs_to(ViewerProfile, foreign_key = profile_id))]
#[diesel(belongs_to(Media))]
#[diesel(table_name = my_list)]
pub struct MyListEntry {
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub added_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = my_list)]
pub struct NewMyListEntry {
  pub profile_id: Uuid,
  pub media_id: Uuid,
}

// --- Media ---
#[derive(Queryable, Selectable, Identifiable, Debug)]
#[diesel(table_name = media)]
pub struct Media {
  pub id: Uuid,
  pub manifest_path: String,
  pub kind: MediaKind,
  /// blake3 content hash of the imported source file; the import pipeline
  /// uses it to dedup re-scans. NULL for legacy rows.
  pub source_hash: Option<String>,
  pub duration_ms: Option<i64>,
  pub release_year: Option<i16>,
  pub season_number: Option<i32>,
  pub episode_number: Option<i32>,
  /// Where the file came from, kept as provenance after moving it into
  /// the media library.
  pub original_path: Option<String>,
}

#[derive(Insertable)]
#[diesel(table_name = media)]
pub struct NewMedia<'a> {
  /// Generated up front by the importer — the storage directory is named
  /// after it before the row exists.
  pub id: Uuid,
  pub manifest_path: &'a str,
  pub kind: MediaKind,
  pub source_hash: Option<&'a str>,
  pub duration_ms: Option<i64>,
  pub release_year: Option<i16>,
  pub season_number: Option<i32>,
  pub episode_number: Option<i32>,
  pub original_path: Option<&'a str>,
}

// --- Media External IDs ---
/// Provider-scoped external identifier (e.g. `tmdb` → `155`,
/// `imdb` → `tt1375666`); mirrors the `ExternalPersonID` proto convention.
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(Media))]
#[diesel(table_name = media_external_ids)]
pub struct MediaExternalId {
  pub id: Uuid,
  pub media_id: Uuid,
  pub provider: String,
  pub value: String,
}

#[derive(Insertable)]
#[diesel(table_name = media_external_ids)]
pub struct NewMediaExternalId<'a> {
  pub media_id: Uuid,
  pub provider: &'a str,
  pub value: &'a str,
}

// --- Metadata Sources ---
/// Registry row for a metadata source (native provider or WASM plugin) that
/// answered during enrichment — the descriptor it reported about itself.
#[derive(Queryable, Selectable, Identifiable, Debug)]
#[diesel(table_name = metadata_source)]
pub struct MetadataSource {
  pub id: String,
  pub name: String,
  pub version: String,
  pub model_version: String,
}

#[derive(Insertable)]
#[diesel(table_name = metadata_source)]
pub struct NewMetadataSource<'a> {
  pub id: &'a str,
  pub name: &'a str,
  pub version: &'a str,
  pub model_version: &'a str,
}

// --- Media Translations ---
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(Media))]
#[diesel(table_name = media_translations)]
pub struct MediaTranslation {
  pub id: Uuid,
  pub media_id: Uuid,
  pub locale: String,
  pub title: String,
  pub synopsis: String,
  pub summary: String,
  pub fts_content: Option<TsVector>,
  pub embedding: Option<PgVector>,
}

#[derive(Insertable)]
#[diesel(table_name = media_translations)]
pub struct NewMediaTranslation<'a> {
  pub media_id: Uuid,
  pub locale: &'a str,
  pub title: &'a str,
  pub synopsis: &'a str,
  pub summary: &'a str,
  pub embedding: Option<PgVector>,
}

// --- Media Track ---
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(Media))]
#[diesel(table_name = media_track)]
pub struct MediaTrack {
  pub id: Uuid,
  pub media_id: Uuid,
  pub track_type: MediaTrackType,
  pub locale: String,
  pub storage_path: String,
  /// Stream index of the track in the original container.
  pub track_index: i32,
  pub codec: Option<String>,
  pub is_default: bool,
  pub is_forced: bool,
  pub channels: Option<i16>,
  pub width: Option<i32>,
  pub height: Option<i32>,
  pub title: Option<String>,
}

#[derive(Insertable)]
#[diesel(table_name = media_track)]
pub struct NewMediaTrack<'a> {
  pub media_id: Uuid,
  pub track_type: MediaTrackType,
  pub locale: &'a str,
  pub storage_path: &'a str,
  pub track_index: i32,
  pub codec: Option<&'a str>,
  pub is_default: bool,
  pub is_forced: bool,
  pub channels: Option<i16>,
  pub width: Option<i32>,
  pub height: Option<i32>,
  pub title: Option<&'a str>,
}

// --- Media Images ---
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(Media))]
#[diesel(table_name = media_images)]
pub struct MediaImage {
  pub id: Uuid,
  pub media_id: Uuid,
  #[diesel(column_name = type_)]
  pub image_type: MediaImageType,
  pub locale: String,
  pub storage_path: String,
}

#[derive(Insertable)]
#[diesel(table_name = media_images)]
pub struct NewMediaImage<'a> {
  pub media_id: Uuid,
  #[diesel(column_name = type_)]
  pub image_type: MediaImageType,
  pub locale: &'a str,
  pub storage_path: &'a str,
}

// --- Recommendations ---
/// One cached suggestion for a viewer profile. `reason` groups rows into the
/// UI lists; `source_media_id` anchors "because you watched" / "similar".
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(primary_key(profile_id, media_id, reason))]
#[diesel(belongs_to(ViewerProfile, foreign_key = profile_id))]
#[diesel(belongs_to(Media, foreign_key = media_id))]
#[diesel(table_name = recommendation)]
pub struct Recommendation {
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub score: f32,
  pub reason: String,
  pub source_media_id: Option<Uuid>,
  pub algorithm: String,
  pub generated_at: DateTime<Utc>,
  pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Insertable)]
#[diesel(table_name = recommendation)]
pub struct NewRecommendation<'a> {
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub score: f32,
  pub reason: &'a str,
  pub source_media_id: Option<Uuid>,
  pub algorithm: &'a str,
  pub expires_at: Option<DateTime<Utc>>,
}

// --- Recommendation feedback ---
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(primary_key(profile_id, media_id))]
#[diesel(belongs_to(ViewerProfile, foreign_key = profile_id))]
#[diesel(belongs_to(Media))]
#[diesel(table_name = media_rating)]
pub struct MediaRating {
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub value: i16,
  pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = media_rating)]
pub struct NewMediaRating {
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub value: i16,
}

/// Implicit interaction event (`impression`, `click`, `play`, `dismiss`) used
/// to re-rank and measure the recommendation lists.
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(ViewerProfile, foreign_key = profile_id))]
#[diesel(belongs_to(Media))]
#[diesel(table_name = recommendation_event)]
pub struct RecommendationEvent {
  pub id: Uuid,
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub kind: String,
  pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = recommendation_event)]
pub struct NewRecommendationEvent<'a> {
  pub profile_id: Uuid,
  pub media_id: Uuid,
  pub kind: &'a str,
}

// --- Genres ---
#[derive(Queryable, Selectable, Identifiable, Debug)]
#[diesel(table_name = genre)]
pub struct Genre {
  pub id: Uuid,
  pub name: String,
}

#[derive(Insertable)]
#[diesel(table_name = genre)]
pub struct NewGenre<'a> {
  pub name: &'a str,
}

#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(primary_key(media_id, genre_id))]
#[diesel(belongs_to(Media))]
#[diesel(belongs_to(Genre))]
#[diesel(table_name = media_genre)]
pub struct MediaGenre {
  pub media_id: Uuid,
  pub genre_id: Uuid,
}

#[derive(Insertable)]
#[diesel(table_name = media_genre)]
pub struct NewMediaGenre {
  pub media_id: Uuid,
  pub genre_id: Uuid,
}

// --- People and credits ---
#[derive(Queryable, Selectable, Identifiable, Debug)]
#[diesel(table_name = person)]
pub struct Person {
  pub id: Uuid,
  pub display_name: String,
  pub given_name: Option<String>,
  pub family_name: Option<String>,
  pub birth_place: Option<String>,
  pub biography: Option<String>,
  pub birth_date: Option<NaiveDate>,
  pub death_date: Option<NaiveDate>,
  pub profile_picture_url: Option<String>,
}

#[derive(Insertable)]
#[diesel(table_name = person)]
pub struct NewPerson<'a> {
  pub display_name: &'a str,
  pub given_name: Option<&'a str>,
  pub family_name: Option<&'a str>,
  pub birth_place: Option<&'a str>,
  pub biography: Option<&'a str>,
  pub birth_date: Option<NaiveDate>,
  pub death_date: Option<NaiveDate>,
  pub profile_picture_url: Option<&'a str>,
}

#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(Person))]
#[diesel(table_name = person_external_ids)]
pub struct PersonExternalId {
  pub id: Uuid,
  pub person_id: Uuid,
  pub provider: String,
  pub value: String,
}

#[derive(Insertable)]
#[diesel(table_name = person_external_ids)]
pub struct NewPersonExternalId<'a> {
  pub person_id: Uuid,
  pub provider: &'a str,
  pub value: &'a str,
}

/// One person's involvement in a title. `roles` holds `CreditRole` values
/// from `dionysus_metadata_model` (e.g. `ACTOR`, `DIRECTOR`).
#[derive(Queryable, Selectable, Identifiable, Associations, Debug)]
#[diesel(belongs_to(Media))]
#[diesel(belongs_to(Person))]
#[diesel(table_name = media_credit)]
pub struct MediaCredit {
  pub id: Uuid,
  pub media_id: Uuid,
  pub person_id: Uuid,
  pub roles: Vec<String>,
  pub characters: Vec<String>,
  pub billing_order: i32,
}

#[derive(Insertable)]
#[diesel(table_name = media_credit)]
pub struct NewMediaCredit {
  pub media_id: Uuid,
  pub person_id: Uuid,
  pub roles: Vec<String>,
  pub characters: Vec<String>,
  pub billing_order: i32,
}
