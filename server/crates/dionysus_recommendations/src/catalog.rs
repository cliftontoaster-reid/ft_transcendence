use std::sync::{Mutex, MutexGuard};

use diesel::PgConnection;
use dionysus_db::catalog;
use dionysus_proto::dionysus::{
  common::v1::Uuid as ProtoUuid,
  media::v1::{
    GetMediaRequest, GetMediaResponse, ListMediaRequest, ListMediaResponse, MediaCard,
    SearchMediaRequest, SearchMediaResponse, media_catalog_service_server::MediaCatalogService,
  },
};
use tonic::{Request, Response, Status};
use uuid::Uuid;

const MAX_LIMIT: u32 = 100;
const DEFAULT_LIMIT: u32 = 24;

pub struct MediaCatalogServiceImpl {
  connection: Mutex<PgConnection>,
}

impl MediaCatalogServiceImpl {
  pub fn new(connection: PgConnection) -> Self {
    Self {
      connection: Mutex::new(connection),
    }
  }

  fn connection(&self) -> Result<MutexGuard<'_, PgConnection>, Status> {
    self
      .connection
      .lock()
      .map_err(|_| Status::internal("database connection lock poisoned"))
  }

  fn db_err(error: diesel::result::Error) -> Status {
    tracing::error!(?error, "media catalog query failed");
    Status::internal("media catalog query failed")
  }

  fn id_from_proto(id: Option<ProtoUuid>, field: &str) -> Result<Uuid, Status> {
    let bytes = id
      .map(|id| id.value)
      .ok_or_else(|| Status::invalid_argument(format!("{field} is required")))?;
    Uuid::from_slice(&bytes)
      .map_err(|_| Status::invalid_argument(format!("{field} must be a 16-byte UUID")))
  }

  fn id_to_proto(id: Uuid) -> ProtoUuid {
    ProtoUuid {
      value: id.as_bytes().to_vec(),
    }
  }

  fn limit(value: u32) -> i64 {
    let v = if value == 0 { DEFAULT_LIMIT } else { value };
    v.clamp(1, MAX_LIMIT) as i64
  }

  fn locale(value: &str) -> &str {
    let v = value.trim();
    if v.is_empty() { "en" } else { v }
  }

  fn card(row: catalog::MediaCardRow) -> MediaCard {
    let poster_url = row
      .poster_path
      .as_deref()
      .filter(|p| !p.is_empty())
      .map(|_| format!("/media/{}/poster", row.id));
    MediaCard {
      id: Some(Self::id_to_proto(row.id)),
      title: if row.title.trim().is_empty() {
        "Untitled".to_string()
      } else {
        row.title
      },
      release_year: row.release_year.unwrap_or(0) as i32,
      kind: row.kind,
      poster_url: poster_url.unwrap_or_default(),
      duration_ms: row.duration_ms.unwrap_or(0),
    }
  }
}

#[tonic::async_trait]
impl MediaCatalogService for MediaCatalogServiceImpl {
  async fn list_media(
    &self,
    request: Request<ListMediaRequest>,
  ) -> Result<Response<ListMediaResponse>, Status> {
    let req = request.into_inner();
    let limit = Self::limit(req.limit);
    let offset = (req.offset as i64).max(0);
    let locale = Self::locale(&req.locale).to_string();
    let mut conn = self.connection()?;
    let rows = catalog::list_media(&mut conn, &locale, limit, offset).map_err(Self::db_err)?;
    Ok(Response::new(ListMediaResponse {
      items: rows.into_iter().map(Self::card).collect(),
    }))
  }

  async fn search_media(
    &self,
    request: Request<SearchMediaRequest>,
  ) -> Result<Response<SearchMediaResponse>, Status> {
    let req = request.into_inner();
    let query = req.query.trim().to_string();
    if query.is_empty() {
      return Ok(Response::new(SearchMediaResponse { items: vec![] }));
    }
    let limit = Self::limit(req.limit);
    let locale = Self::locale(&req.locale).to_string();
    let mut conn = self.connection()?;
    let rows = catalog::search_media(&mut conn, &locale, &query, limit).map_err(Self::db_err)?;
    Ok(Response::new(SearchMediaResponse {
      items: rows.into_iter().map(Self::card).collect(),
    }))
  }

  async fn get_media(
    &self,
    request: Request<GetMediaRequest>,
  ) -> Result<Response<GetMediaResponse>, Status> {
    let req = request.into_inner();
    let id = Self::id_from_proto(req.id, "id")?;
    let locale = Self::locale(&req.locale).to_string();
    let mut conn = self.connection()?;
    let row = catalog::get_media(&mut conn, &locale, id).map_err(Self::db_err)?;
    let item = row.map(Self::card);
    match item {
      Some(item) => Ok(Response::new(GetMediaResponse { item: Some(item) })),
      None => Err(Status::not_found("media not found")),
    }
  }
}
