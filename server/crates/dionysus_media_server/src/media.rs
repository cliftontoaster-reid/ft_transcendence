use std::path::Path;

use rocket::State;
use rocket::http::{ContentType, Status};
use rocket::request::{FromRequest, Outcome, Request};
use rocket::response::{self, Responder, Response};
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
use uuid::Uuid;

use dionysus_db::types::media_track_type::MediaTrackType;

use crate::config::AppConfig;
use crate::source;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ByteRange {
  start: u64,
  end: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RangeSelection {
  Full,
  Partial(ByteRange),
  Unsatisfiable,
}

pub(crate) struct RangeHeader(Option<String>);

#[rocket::async_trait]
impl<'r> FromRequest<'r> for RangeHeader {
  type Error = std::convert::Infallible;

  async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
    Outcome::Success(Self(request.headers().get_one("Range").map(str::to_owned)))
  }
}

pub(crate) struct SessionCookie(String);

#[rocket::async_trait]
impl<'r> FromRequest<'r> for SessionCookie {
  type Error = Status;

  async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
    let cookie = request.headers().get_one("Cookie").and_then(session_cookie);
    match cookie {
      Some(cookie) => Outcome::Success(Self(cookie.to_owned())),
      None => Outcome::Error((Status::Unauthorized, Status::Unauthorized)),
    }
  }
}

#[derive(Clone)]
pub(crate) struct AuthService {
  endpoint: String,
  client: reqwest::Client,
}

impl AuthService {
  fn new(base_url: &str) -> Self {
    Self {
      endpoint: format!("{}/auth/session", base_url.trim_end_matches('/')),
      client: reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .expect("default authentication client configuration is valid"),
    }
  }

  pub(crate) fn from_env() -> Self {
    let base_url =
      std::env::var("AUTH_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".to_string());
    Self::new(&base_url)
  }

  async fn validate(&self, cookie: &str) -> Result<(), Status> {
    let response = self
      .client
      .get(&self.endpoint)
      .header(
        reqwest::header::COOKIE,
        format!("dionysus_session={cookie}"),
      )
      .send()
      .await
      .map_err(|error| {
        tracing::warn!(?error, "authentication service request failed");
        Status::ServiceUnavailable
      })?;
    let status = response.status();
    if status.is_success() {
      Ok(())
    } else if status == reqwest::StatusCode::UNAUTHORIZED
      || status == reqwest::StatusCode::FORBIDDEN
    {
      Err(Status::Unauthorized)
    } else {
      tracing::warn!(%status, "authentication service rejected media session check");
      Err(Status::BadGateway)
    }
  }
}

fn session_cookie(header: &str) -> Option<&str> {
  header.split(';').find_map(|part| {
    let (name, value) = part.trim().split_once('=')?;
    (name == "dionysus_session" && !value.is_empty()).then_some(value)
  })
}

pub(crate) struct MediaResponse(Response<'static>);

impl<'r> Responder<'r, 'static> for MediaResponse {
  fn respond_to(self, _: &'r Request<'_>) -> response::Result<'static> {
    Ok(self.0)
  }
}

fn select_range(header: Option<&str>, size: u64) -> RangeSelection {
  let Some(header) = header else {
    return RangeSelection::Full;
  };
  let Some((unit, value)) = header.trim().split_once('=') else {
    return RangeSelection::Full;
  };
  if !unit.eq_ignore_ascii_case("bytes") || value.contains(',') {
    return RangeSelection::Full;
  }
  let Some((start, end)) = value.trim().split_once('-') else {
    return RangeSelection::Full;
  };
  if end.contains('-') || (start.is_empty() && end.is_empty()) {
    return RangeSelection::Full;
  }
  if size == 0 {
    return RangeSelection::Unsatisfiable;
  }

  if start.is_empty() {
    let Ok(suffix_length) = end.parse::<u64>() else {
      return RangeSelection::Full;
    };
    if suffix_length == 0 {
      return RangeSelection::Unsatisfiable;
    }
    return RangeSelection::Partial(ByteRange {
      start: size.saturating_sub(suffix_length),
      end: size - 1,
    });
  }

  let Ok(start) = start.parse::<u64>() else {
    return RangeSelection::Full;
  };
  if start >= size {
    return RangeSelection::Unsatisfiable;
  }
  let end = if end.is_empty() {
    size - 1
  } else {
    let Ok(end) = end.parse::<u64>() else {
      return RangeSelection::Full;
    };
    if end < start {
      return RangeSelection::Unsatisfiable;
    }
    end.min(size - 1)
  };

  RangeSelection::Partial(ByteRange { start, end })
}

fn media_content_type(path: &Path) -> ContentType {
  path
    .extension()
    .and_then(|extension| extension.to_str())
    .and_then(ContentType::from_extension)
    .unwrap_or_else(|| ContentType::new("application", "octet-stream"))
}

/// `GET /media/{media_id}/video` serves the original container without
/// transcoding and supports single-byte-range requests for seeking.
#[rocket::get("/media/<media_id>/video")]
pub async fn video_file(
  media_id: &str,
  range_header: RangeHeader,
  session_cookie: SessionCookie,
  auth_service: &State<AuthService>,
  config: &State<AppConfig>,
) -> Result<MediaResponse, Status> {
  auth_service.validate(&session_cookie.0).await?;
  let id = Uuid::parse_str(media_id).map_err(|_| Status::BadRequest)?;
  let path = source::resolve_source(&config.media_root, &id, MediaTrackType::Video)
    .await
    .ok_or(Status::NotFound)?;

  let media_root = tokio::fs::canonicalize(&config.media_root)
    .await
    .map_err(|_| Status::InternalServerError)?;
  let path = tokio::fs::canonicalize(path)
    .await
    .map_err(|_| Status::NotFound)?;
  if !path.starts_with(&media_root) {
    return Err(Status::NotFound);
  }
  let metadata = tokio::fs::metadata(&path)
    .await
    .map_err(|_| Status::NotFound)?;
  if !metadata.is_file() {
    return Err(Status::NotFound);
  }
  let size = metadata.len();

  let selection = select_range(range_header.0.as_deref(), size);
  if selection == RangeSelection::Unsatisfiable {
    let response = Response::build()
      .status(Status::RangeNotSatisfiable)
      .header(media_content_type(&path))
      .raw_header("Accept-Ranges", "bytes")
      .raw_header("Content-Range", format!("bytes */{size}"))
      .sized_body(Some(0), std::io::Cursor::new(Vec::<u8>::new()))
      .finalize();
    return Ok(MediaResponse(response));
  }

  let (status, start, length) = match selection {
    RangeSelection::Full => (Status::Ok, 0, size),
    RangeSelection::Partial(range) => (
      Status::PartialContent,
      range.start,
      range.end - range.start + 1,
    ),
    RangeSelection::Unsatisfiable => return Err(Status::RangeNotSatisfiable),
  };

  let mut file = tokio::fs::File::open(&path)
    .await
    .map_err(|_| Status::NotFound)?;
  file
    .seek(SeekFrom::Start(start))
    .await
    .map_err(|_| Status::InternalServerError)?;

  let mut response = Response::build();
  response
    .status(status)
    .header(media_content_type(&path))
    .raw_header("Accept-Ranges", "bytes");
  if let RangeSelection::Partial(range) = selection {
    response.raw_header(
      "Content-Range",
      format!("bytes {}-{}/{size}", range.start, range.end),
    );
  }
  let response = response
    .raw_header("Content-Length", length.to_string())
    .streamed_body(file.take(length))
    .finalize();
  Ok(MediaResponse(response))
}

/// `GET /media/{media_id}/poster` serves poster/thumbnail artwork.
#[rocket::get("/media/<media_id>/poster")]
pub async fn poster_file(
  media_id: &str,
  session_cookie: SessionCookie,
  auth_service: &State<AuthService>,
  config: &State<AppConfig>,
) -> Result<MediaResponse, Status> {
  auth_service.validate(&session_cookie.0).await?;
  let id = Uuid::parse_str(media_id).map_err(|_| Status::BadRequest)?;
  let path = source::resolve_poster(&config.media_root, &id)
    .await
    .ok_or(Status::NotFound)?;

  let media_root = tokio::fs::canonicalize(&config.media_root)
    .await
    .map_err(|_| Status::InternalServerError)?;
  let path = tokio::fs::canonicalize(path)
    .await
    .map_err(|_| Status::NotFound)?;
  if !path.starts_with(&media_root) {
    return Err(Status::NotFound);
  }
  let metadata = tokio::fs::metadata(&path)
    .await
    .map_err(|_| Status::NotFound)?;
  if !metadata.is_file() {
    return Err(Status::NotFound);
  }
  let file = tokio::fs::File::open(&path)
    .await
    .map_err(|_| Status::NotFound)?;
  let size = metadata.len();
  let response = Response::build()
    .status(Status::Ok)
    .header(media_content_type(&path))
    .raw_header("Cache-Control", "public, max-age=3600")
    .sized_body(Some(size as usize), file)
    .finalize();
  Ok(MediaResponse(response))
}

#[cfg(test)]
mod tests {
  use super::*;
  use rocket::http::Header;
  use tokio::io::AsyncWriteExt;

  async fn mock_auth_server(
    status: &'static str,
    request_count: usize,
  ) -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
      .await
      .expect("bind mock auth server");
    let address = listener.local_addr().expect("mock auth address");
    let task = tokio::spawn(async move {
      for _ in 0..request_count {
        let (mut stream, _) = listener.accept().await.expect("accept auth request");
        let mut request = [0; 2048];
        let _ = stream.read(&mut request).await;
        let response =
          format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        stream
          .write_all(response.as_bytes())
          .await
          .expect("respond to auth request");
      }
    });
    (format!("http://{address}"), task)
  }

  #[test]
  fn range_selection_handles_closed_open_and_suffix_ranges() {
    assert_eq!(
      select_range(Some("bytes=2-5"), 10),
      RangeSelection::Partial(ByteRange { start: 2, end: 5 })
    );
    assert_eq!(
      select_range(Some("bytes=7-"), 10),
      RangeSelection::Partial(ByteRange { start: 7, end: 9 })
    );
    assert_eq!(
      select_range(Some("bytes=-3"), 10),
      RangeSelection::Partial(ByteRange { start: 7, end: 9 })
    );
  }

  #[test]
  fn range_selection_clamps_end_and_rejects_unsatisfiable_ranges() {
    assert_eq!(
      select_range(Some("bytes=8-99"), 10),
      RangeSelection::Partial(ByteRange { start: 8, end: 9 })
    );
    assert_eq!(
      select_range(Some("bytes=10-"), 10),
      RangeSelection::Unsatisfiable
    );
    assert_eq!(
      select_range(Some("bytes=-0"), 10),
      RangeSelection::Unsatisfiable
    );
    assert_eq!(
      select_range(Some("bytes=4-2"), 10),
      RangeSelection::Unsatisfiable
    );
  }

  #[test]
  fn malformed_or_multi_ranges_fall_back_to_full_response() {
    assert_eq!(select_range(None, 10), RangeSelection::Full);
    assert_eq!(
      select_range(Some("bytes=abc-def"), 10),
      RangeSelection::Full
    );
    assert_eq!(
      select_range(Some("bytes=0-1,4-5"), 10),
      RangeSelection::Full
    );
    assert_eq!(select_range(Some("items=0-1"), 10), RangeSelection::Full);
  }

  #[tokio::test]
  async fn route_streams_partial_file_content() {
    let directory = tempfile::tempdir().expect("temp dir");
    let media_id = Uuid::new_v4();
    let media_dir = directory.path().join(media_id.to_string());
    tokio::fs::create_dir_all(&media_dir)
      .await
      .expect("media dir");
    tokio::fs::write(media_dir.join("sample.mp4"), b"0123456789")
      .await
      .expect("write fixture");

    let config = AppConfig {
      media_root: directory.path().to_path_buf(),
    };
    let (auth_url, auth_task) = mock_auth_server("200 OK", 3).await;
    let auth_service = AuthService::new(&auth_url);
    let client =
      rocket::local::asynchronous::Client::tracked(crate::build_rocket(config, auth_service))
        .await
        .expect("client");
    let session = Uuid::new_v4();
    let response = client
      .get(format!("/media/{media_id}/video"))
      .header(Header::new("Range", "bytes=2-5"))
      .header(Header::new("Cookie", format!("dionysus_session={session}")))
      .dispatch()
      .await;

    assert_eq!(response.status(), Status::PartialContent);
    assert_eq!(
      response.headers().get_one("Content-Range"),
      Some("bytes 2-5/10")
    );
    assert_eq!(response.headers().get_one("Content-Length"), Some("4"));
    assert_eq!(response.into_string().await.as_deref(), Some("2345"));

    let response = client
      .get(format!("/media/{media_id}/video"))
      .header(Header::new("Cookie", format!("dionysus_session={session}")))
      .dispatch()
      .await;
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.headers().get_one("Content-Length"), Some("10"));
    assert_eq!(response.into_string().await.as_deref(), Some("0123456789"));

    let response = client
      .get(format!("/media/{media_id}/video"))
      .header(Header::new("Range", "bytes=10-"))
      .header(Header::new("Cookie", format!("dionysus_session={session}")))
      .dispatch()
      .await;
    assert_eq!(response.status(), Status::RangeNotSatisfiable);
    assert_eq!(
      response.headers().get_one("Content-Range"),
      Some("bytes */10")
    );
    auth_task.await.expect("mock auth task");
  }

  #[tokio::test]
  async fn route_rejects_requests_without_a_session_cookie() {
    let directory = tempfile::tempdir().expect("temp dir");
    let config = AppConfig {
      media_root: directory.path().to_path_buf(),
    };
    let client = rocket::local::asynchronous::Client::tracked(crate::build_rocket(
      config,
      AuthService::new("http://127.0.0.1:1"),
    ))
    .await
    .expect("client");

    let response = client
      .get("/media/00000000-0000-0000-0000-000000000000/video")
      .dispatch()
      .await;
    assert_eq!(response.status(), Status::Unauthorized);
  }

  #[tokio::test]
  async fn route_rejects_sessions_declined_by_auth_service() {
    let directory = tempfile::tempdir().expect("temp dir");
    let config = AppConfig {
      media_root: directory.path().to_path_buf(),
    };
    let (auth_url, auth_task) = mock_auth_server("401 Unauthorized", 1).await;
    let client = rocket::local::asynchronous::Client::tracked(crate::build_rocket(
      config,
      AuthService::new(&auth_url),
    ))
    .await
    .expect("client");

    let response = client
      .get("/media/00000000-0000-0000-0000-000000000000/video")
      .header(Header::new("Cookie", "dionysus_session=invalid"))
      .dispatch()
      .await;
    assert_eq!(response.status(), Status::Unauthorized);
    auth_task.await.expect("mock auth task");
  }
}
