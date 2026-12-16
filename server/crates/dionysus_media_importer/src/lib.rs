//! Media import pipeline: move each source container into the media library
//! unchanged, record its probed tracks, and enrich it with provider metadata
//! (TMDB/OMDb here, WASM plugins in Phase 6).

pub mod config;
pub mod metadata;
pub mod parser;
pub mod pipeline;
pub mod scanner;
