//! Media import pipeline: scan a directory, copy each container into the
//! media library, record `media`/`media_track` rows, then enrich with
//! provider metadata (TMDB/OMDb here, WASM plugins in Phase 6).
//!
//! No encoder, no transcoding: the source file is copied as-is and served
//! directly by the media server.

pub mod config;
pub mod metadata;
pub mod parser;
pub mod pipeline;
pub mod queue;
pub mod scanner;
pub mod watch;
