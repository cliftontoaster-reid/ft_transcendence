use std::sync::Mutex;

use diesel::PgConnection;
use dionysus_db::{
  media_images::{image_url, poster_storage_path},
  playback::find_playback,
};
use dionysus_proto::dionysus::{
  common::v1::Uuid as ProtoUuid,
  media::v1::MediaId,
  playback::v1::{
    GetPlaybackRequest, GetPlaybackResponse, PlaybackInfo, playback_service_server::PlaybackService,
  },
};
use tonic::{Request, Response, Status};
use uuid::Uuid;

pub struct PlaybackServiceImpl {
  connection: Mutex<PgConnection>,
  media_server_public_url: String,
}

impl PlaybackServiceImpl {
  pub fn new(connection: PgConnection, media_server_public_url: String) -> Self {
    Self {
      connection: Mutex::new(connection),
      media_server_public_url,
    }
  }

  fn connection(&self) -> Result<std::sync::MutexGuard<'_, PgConnection>, Status> {
    self
      .connection
      .lock()
      .map_err(|_| Status::internal("database connection lock poisoned"))
  }

  fn database_error(error: diesel::result::Error) -> Status {
    tracing::error!(?error, "playback query failed");
    Status::internal("playback query failed")
  }

  fn id_from_proto(id: Option<MediaId>, field: &str) -> Result<Uuid, Status> {
    let bytes = id
      .and_then(|id| id.value)
      .map(|uuid| uuid.value)
      .ok_or_else(|| Status::invalid_argument(format!("{field} is required")))?;
    Uuid::from_slice(&bytes)
      .map_err(|_| Status::invalid_argument(format!("{field} must be a 16-byte UUID")))
  }

  fn id_to_proto(id: Uuid) -> MediaId {
    MediaId {
      value: Some(ProtoUuid {
        value: id.as_bytes().to_vec(),
      }),
    }
  }
}

fn file_url(base: &str, media_id: Uuid) -> String {
  format!(
    "{}/media/{media_id}/file",
    base.trim_end_matches('/')
  )
}

#[tonic::async_trait]
impl PlaybackService for PlaybackServiceImpl {
  async fn get_playback(
    &self,
    request: Request<GetPlaybackRequest>,
  ) -> Result<Response<GetPlaybackResponse>, Status> {
    let request = request.into_inner();
    let media_id = Self::id_from_proto(request.media_id, "media_id")?;

    let mut connection = self.connection()?;
    let record = find_playback(&mut connection, media_id, &request.locale)
      .map_err(Self::database_error)?
      .ok_or_else(|| Status::not_found("media not found"))?;

    if !record.has_video {
      return Err(Status::failed_precondition("media has no video track"));
    }

    let poster_url = poster_storage_path(&mut connection, record.media_id, &request.locale)
      .map_err(Self::database_error)?
      .and_then(|path| image_url(&self.media_server_public_url, &path))
      .unwrap_or_default();

    let playback = PlaybackInfo {
      media_id: Some(Self::id_to_proto(record.media_id)),
      file_url: file_url(&self.media_server_public_url, record.media_id),
      title: record.title,
      duration_ms: record.duration_ms.unwrap_or_default(),
      poster_url,
    };

    Ok(Response::new(GetPlaybackResponse {
      playback: Some(playback),
    }))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn file_url_joins_without_a_double_slash() {
    let id = Uuid::from_bytes([0; 16]);
    assert_eq!(
      file_url("http://localhost:8001/", id),
      "http://localhost:8001/media/00000000-0000-0000-0000-000000000000/file"
    );
  }

  #[test]
  fn proto_id_must_be_sixteen_bytes() {
    let short = MediaId {
      value: Some(ProtoUuid { value: vec![0; 15] }),
    };
    assert!(PlaybackServiceImpl::id_from_proto(Some(short), "media_id").is_err());
  }

  #[test]
  fn proto_id_round_trips() {
    let id = Uuid::new_v4();
    let proto = PlaybackServiceImpl::id_to_proto(id);
    assert_eq!(
      PlaybackServiceImpl::id_from_proto(Some(proto), "media_id").unwrap(),
      id
    );
  }
}
