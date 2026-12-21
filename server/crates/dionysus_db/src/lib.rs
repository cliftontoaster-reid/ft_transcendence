use diesel::{
  dsl::exists,
  prelude::*,
  result::{DatabaseErrorKind, Error as DieselError},
};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use dotenvy::dotenv;
use std::{env, error::Error};
use uuid::Uuid;

pub mod catalog;
pub mod models;
pub mod recommendations;
pub mod schema;
pub mod types;

use schema::{user_friend_requests, user_friends, users};

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("../../migrations");

pub fn establish_connection() -> PgConnection {
  dotenv().ok();

  let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
  PgConnection::establish(&database_url)
    .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}

/// Non-panicking [`establish_connection`]: `None` when `DATABASE_URL` is
/// unset or the connection fails, so services can degrade to filesystem
/// fallbacks instead of refusing to start.
pub fn try_establish_connection() -> Option<PgConnection> {
  dotenv().ok();

  let database_url = env::var("DATABASE_URL").ok()?;
  PgConnection::establish(&database_url).ok()
}

pub fn run_migrations(
  conn: &mut PgConnection,
) -> Result<(), Box<dyn Error + Send + Sync + 'static>> {
  conn.run_pending_migrations(MIGRATIONS)?;
  Ok(())
}

pub fn find_user(conn: &mut PgConnection, user_id: Uuid) -> QueryResult<Option<models::User>> {
  users::table
    .find(user_id)
    .select(models::User::as_select())
    .first(conn)
    .optional()
}

pub fn find_user_by_username(
  conn: &mut PgConnection,
  username: &str,
) -> QueryResult<Option<models::User>> {
  users::table
    .filter(users::username.eq(username))
    .select(models::User::as_select())
    .first(conn)
    .optional()
}

/// Users matching `user_ids`, in no particular order. Unknown ids are skipped.
pub fn find_users_by_ids(
  conn: &mut PgConnection,
  user_ids: &[Uuid],
) -> QueryResult<Vec<models::User>> {
  users::table
    .filter(users::id.eq_any(user_ids))
    .select(models::User::as_select())
    .load(conn)
}

pub fn username_exists(conn: &mut PgConnection, username: &str) -> QueryResult<bool> {
  diesel::select(exists(users::table.filter(users::username.eq(username)))).get_result(conn)
}

pub fn create_user(
  conn: &mut PgConnection,
  new_user: models::NewUser<'_>,
) -> QueryResult<models::User> {
  diesel::insert_into(users::table)
    .values(new_user)
    .returning(models::User::as_returning())
    .get_result(conn)
}

pub fn update_user_profile(
  conn: &mut PgConnection,
  user_id: Uuid,
  changes: models::UserProfileChanges<'_>,
) -> QueryResult<models::User> {
  if let Some(username) = changes.username {
    diesel::update(users::table.find(user_id))
      .set(users::username.eq(username))
      .execute(conn)?;
  }
  if let Some(display_name) = changes.display_name {
    diesel::update(users::table.find(user_id))
      .set(users::display_name.eq(display_name))
      .execute(conn)?;
  }
  if let Some(bio) = changes.bio {
    diesel::update(users::table.find(user_id))
      .set(users::bio.eq(bio))
      .execute(conn)?;
  }
  if let Some(avatar_url) = changes.avatar_url {
    diesel::update(users::table.find(user_id))
      .set(users::avatar_url.eq(avatar_url))
      .execute(conn)?;
  }
  if let Some(banner_url) = changes.banner_url {
    diesel::update(users::table.find(user_id))
      .set(users::banner_url.eq(banner_url))
      .execute(conn)?;
  }
  if let Some(age_bracket) = changes.age_bracket {
    diesel::update(users::table.find(user_id))
      .set(users::age_bracket.eq(age_bracket))
      .execute(conn)?;
  }

  find_user(conn, user_id)?.ok_or(diesel::result::Error::NotFound)
}

pub fn add_user_friend(conn: &mut PgConnection, user_id: Uuid, friend_id: Uuid) -> QueryResult<()> {
  conn.transaction(|conn| {
    let friendship = models::NewUserFriend { user_id, friend_id };
    let reciprocal = models::NewUserFriend {
      user_id: friend_id,
      friend_id: user_id,
    };

    diesel::insert_into(user_friends::table)
      .values(friendship)
      .on_conflict_do_nothing()
      .execute(conn)?;
    diesel::insert_into(user_friends::table)
      .values(reciprocal)
      .on_conflict_do_nothing()
      .execute(conn)?;
    Ok(())
  })
}

pub fn remove_user_friend(
  conn: &mut PgConnection,
  user_id: Uuid,
  friend_id: Uuid,
) -> QueryResult<()> {
  conn.transaction(|conn| {
    diesel::delete(
      user_friends::table
        .filter(user_friends::user_id.eq(user_id))
        .filter(user_friends::friend_id.eq(friend_id)),
    )
    .execute(conn)?;
    diesel::delete(
      user_friends::table
        .filter(user_friends::user_id.eq(friend_id))
        .filter(user_friends::friend_id.eq(user_id)),
    )
    .execute(conn)?;
    Ok(())
  })
}

pub fn list_user_friends(conn: &mut PgConnection, user_id: Uuid) -> QueryResult<Vec<models::User>> {
  user_friends::table
    .inner_join(users::table.on(users::id.eq(user_friends::friend_id)))
    .filter(user_friends::user_id.eq(user_id))
    .filter(users::disabled.eq(false))
    .select(models::User::as_select())
    .order(users::username.asc().nulls_last())
    .load(conn)
}

pub fn send_user_friend_request(
  conn: &mut PgConnection,
  sender_id: Uuid,
  recipient_id: Uuid,
) -> QueryResult<()> {
  diesel::insert_into(user_friend_requests::table)
    .values(models::NewUserFriendRequest {
      sender_id,
      recipient_id,
    })
    .on_conflict_do_nothing()
    .execute(conn)?;
  Ok(())
}

pub fn list_incoming_friend_requests(
  conn: &mut PgConnection,
  recipient_id: Uuid,
) -> QueryResult<Vec<models::User>> {
  user_friend_requests::table
    .inner_join(users::table.on(users::id.eq(user_friend_requests::sender_id)))
    .filter(user_friend_requests::recipient_id.eq(recipient_id))
    .filter(users::disabled.eq(false))
    .select(models::User::as_select())
    .order(users::username.asc().nulls_last())
    .load(conn)
}

pub fn list_outgoing_friend_requests(
  conn: &mut PgConnection,
  sender_id: Uuid,
) -> QueryResult<Vec<models::User>> {
  user_friend_requests::table
    .inner_join(users::table.on(users::id.eq(user_friend_requests::recipient_id)))
    .filter(user_friend_requests::sender_id.eq(sender_id))
    .filter(users::disabled.eq(false))
    .select(models::User::as_select())
    .order(users::username.asc().nulls_last())
    .load(conn)
}

pub fn respond_to_friend_request(
  conn: &mut PgConnection,
  recipient_id: Uuid,
  sender_id: Uuid,
  accept: bool,
) -> QueryResult<()> {
  conn.transaction(|conn| {
    let deleted = diesel::delete(
      user_friend_requests::table
        .filter(user_friend_requests::sender_id.eq(sender_id))
        .filter(user_friend_requests::recipient_id.eq(recipient_id)),
    )
    .execute(conn)?;
    if deleted == 0 {
      return Err(DieselError::NotFound);
    }

    if accept {
      diesel::delete(
        user_friend_requests::table
          .filter(user_friend_requests::sender_id.eq(recipient_id))
          .filter(user_friend_requests::recipient_id.eq(sender_id)),
      )
      .execute(conn)?;
      diesel::insert_into(user_friends::table)
        .values((
          user_friends::user_id.eq(recipient_id),
          user_friends::friend_id.eq(sender_id),
        ))
        .on_conflict_do_nothing()
        .execute(conn)?;
      diesel::insert_into(user_friends::table)
        .values((
          user_friends::user_id.eq(sender_id),
          user_friends::friend_id.eq(recipient_id),
        ))
        .on_conflict_do_nothing()
        .execute(conn)?;
    }
    Ok(())
  })
}

pub fn validate_profile(
  username: Option<&str>,
  display_name: Option<&str>,
  bio: Option<&str>,
  avatar_url: Option<&str>,
  banner_url: Option<&str>,
  age_bracket: Option<i32>,
) -> Result<(), &'static str> {
  if username.is_some_and(|value| value.is_empty() || value.len() > 64) {
    return Err("username must contain between 1 and 64 characters");
  }
  if display_name.is_some_and(|value| value.trim().is_empty() || value.len() > 256) {
    return Err("display_name must contain between 1 and 256 characters");
  }
  if bio.is_some_and(|value| value.len() > 500) {
    return Err("bio must contain at most 500 characters");
  }
  if avatar_url.is_some_and(|value| value.len() > 2048) {
    return Err("avatar_url must contain at most 2048 characters");
  }
  if banner_url.is_some_and(|value| value.len() > 2048) {
    return Err("banner_url must contain at most 2048 characters");
  }
  if age_bracket.is_some_and(|value| !(0..=5).contains(&value)) {
    return Err("age_bracket must be between 0 and 5");
  }
  Ok(())
}

pub fn is_username_conflict(error: &DieselError) -> bool {
  matches!(
    error,
    DieselError::DatabaseError(DatabaseErrorKind::UniqueViolation, _)
  )
}

#[cfg(test)]
mod tests {
  use super::validate_profile;

  #[test]
  fn banner_url_must_fit_the_users_column_limit() {
    let maximum_url = "x".repeat(2048);
    let oversized_url = "x".repeat(2049);

    assert!(validate_profile(None, None, None, None, Some(&maximum_url), None).is_ok());
    assert_eq!(
      validate_profile(None, None, None, None, Some(&oversized_url), None),
      Err("banner_url must contain at most 2048 characters")
    );
  }
}
