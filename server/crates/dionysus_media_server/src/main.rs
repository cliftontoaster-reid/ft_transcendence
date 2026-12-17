mod config;
mod media;
mod source;

use config::AppConfig;

pub(crate) fn build_rocket(
  config: AppConfig,
  auth_service: media::AuthService,
) -> rocket::Rocket<rocket::Build> {
  rocket::build()
    .manage(config)
    .manage(auth_service)
    .mount("/", rocket::routes![media::video_file, media::poster_file])
}

#[rocket::launch]
fn rocket() -> _ {
  let _ = tracing_subscriber::fmt()
    .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
    .try_init();
  build_rocket(AppConfig::from_env(), media::AuthService::from_env())
}
