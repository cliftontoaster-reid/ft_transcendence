use rocket::fairing::{Fairing, Info, Kind};
use rocket::http::{Header, Method, Status};
use rocket::{Request, Response};

/// Allow browsers to fetch media files cross-origin.
///
/// HTML5 video issues `Range` requests, which are not CORS-safelisted, so the
/// preflight must succeed as well. `on_response` rewrites any `OPTIONS`
/// response to `200` and adds the headers below.
pub struct Cors {
  allowed_origin: String,
}

impl Cors {
  pub fn new(allowed_origin: impl Into<String>) -> Self {
    Self {
      allowed_origin: allowed_origin.into(),
    }
  }
}

#[rocket::async_trait]
impl Fairing for Cors {
  fn info(&self) -> Info {
    Info {
      name: "Media CORS",
      kind: Kind::Response,
    }
  }

  async fn on_response<'r>(&self, request: &'r Request<'_>, response: &mut Response<'r>) {
    if matches!(request.method(), Method::Options) {
      response.set_status(Status::Ok);
    }
    response.set_header(Header::new(
      "Access-Control-Allow-Origin",
      self.allowed_origin.clone(),
    ));
    response.set_header(Header::new(
      "Access-Control-Allow-Methods",
      "GET, HEAD, OPTIONS",
    ));
    response.set_header(Header::new(
      "Access-Control-Allow-Headers",
      "Accept, Content-Type, Range",
    ));
    response.set_header(Header::new(
      "Access-Control-Expose-Headers",
      "Accept-Ranges, Content-Length, Content-Range",
    ));
    response.set_header(Header::new("Access-Control-Max-Age", "86400"));
  }
}
