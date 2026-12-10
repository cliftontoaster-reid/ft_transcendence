//! Best-effort filename → title/year/episode extraction. Feeds the metadata
//! search (Phase 4+); when unsure, it returns a cleaned-up title and nothing
//! else rather than guessing.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedName {
  pub title: String,
  pub year: Option<i16>,
  pub season: Option<i32>,
  pub episode: Option<i32>,
  /// Lowercased IMDb id (`tt1375666`), when the name carries one.
  pub imdb_id: Option<String>,
}

impl ParsedName {
  /// A season+episode pair marks the file as a TV episode rather than a
  /// movie — shared by the DB insert and the metadata query.
  pub fn is_episode(&self) -> bool {
    self.season.is_some() && self.episode.is_some()
  }
}

static IMDB_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(tt\d{7,})\b").unwrap());
static SXXEYY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bS(\d{1,2})E(\d{1,3})\b").unwrap());
static X_EPISODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(\d{1,2})x(\d{2,3})\b").unwrap());
static YEAR_IN_PARENS: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"[\[(](19|20)\d{2}[\])]").unwrap());
static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(19|20)\d{2}\b").unwrap());
static BRACKET_GROUP: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"[\[(][^\])]*[\])]|\{[^}]*\}").unwrap());
static COMPOUND_RELEASE_TAG: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(
    r"(?i)\b(?:web[-. ]?(?:dl|rip|mux)|blu[-. ]?ray|dts[-. ]?hd(?:[-. ]?ma)?|dolby[-. ]?(?:vision|atmos)|director'?s[-. ]?cut|extended[-. ]?(?:cut|edition)|special[-. ]?edition|collector'?s[-. ]?edition|limited[-. ]?edition|open[-. ]?matte|dual[-. ]?audio|multi[-. ]?audio|[hx]\.?(?:264|265)|(?:ddp?|aac|ac3|eac3|truehd)[-. ]?(?:2\.0|5\.1|7\.1))\b",
  )
  .unwrap()
});

/// Scene/release tokens that end the title portion of a name.
/// Avoid common English words (`max`, `real`, `film`, `complete`, `part`, `hd`, etc.)
/// that appear in real movie titles.
const QUALITY_TOKENS: &[&str] = &[
  // Resolution / quality
  "4320p", "2160p", "1440p", "1080p", "1080i", "720p", "720i", "576p", "576i", "480p", "480i",
  "360p", "4k", "8k", "uhd", "fhd", "qhd",
  // Source
  "bluray", "blu-ray", "bdrip", "brrip", "bdremux", "remux", "bd25", "bd50",
  "webrip", "webdl", "web-dl", "webmux", "hdtv", "pdtv", "dsrip",
  "dvdrip", "dvdr", "dvdscr", "dvd5", "dvd9", "hddvd",
  "hdrip", "camrip", "hdcam", "hdts", "telesync", "telecine", "workprint", "vodrip",
  // Streaming service acronyms (unambiguous)
  "amzn", "atvp", "dsnp", "hmax", "pcok", "pmtp",
  // Video codec / bit depth
  "x265", "x264", "h265", "h264", "hevc", "avc", "xvid", "divx", "mpeg2", "mpeg4",
  "av1", "vp9", "vp8", "prores", "dnxhd", "vc1", "vc-1", "10bit", "8bit", "12bit", "hi10p", "hi10",
  // Audio codec / channels
  "aac", "ac3", "eac3", "ddp", "dts", "dts-hd", "dtshd", "dts-ma", "dts-x", "truehd", "atmos",
  "flac", "opus", "lpcm", "vorbis", "ddp5", "dd5", "ddp7", "dd7", "ddp2", "dd2", "aac2", "aac5",
  "6ch", "8ch", "2ch",
  // HDR / color
  "hdr", "hdr10", "hdr10plus", "hdr10+", "dovi", "dolbyvision", "hlg", "sdr",
  // Release / edition tags
  "proper", "repack", "rerip", "unrated", "remastered", "criterion", "imax",
  "hsbs", "fsbs", "readnfo", "nfofix", "dirfix", "subfix", "dubfix", "syncfix",
  "multi", "subbed", "dubbed", "hardsubbed", "softsubbed",
];

/// Sentinel inserted for compound release tags before `.` / `_` normalization so
/// `clean_title` stops at the tag even when it spans multiple words (`Director's Cut`, `H.265`, `DDP5.1`).
const TAG_SENTINEL: &str = " __RELEASE_TAG__ ";

/// Parse a file *stem* (extension already stripped).
pub fn parse(stem: &str) -> ParsedName {
  let mut parsed_imdb_id: Option<String> = None;
  let mut rest = stem.replace('_', " ");

  if let Some(caps) = IMDB_ID.captures(&rest) {
    let full = caps.get(0).unwrap().as_str().to_string();
    let id = caps[1].to_lowercase();
    rest = rest.replace(&full, " ");
    parsed_imdb_id = Some(id);
  }
  let imdb_id = parsed_imdb_id;

  let mut season: Option<i32> = None;
  let mut episode: Option<i32> = None;
  if let Some(caps) = SXXEYY
    .captures(&rest)
    .or_else(|| X_EPISODE.captures(&rest))
  {
    let full = caps.get(0).unwrap().as_str().to_string();
    let s = caps[1].parse().ok();
    let e = caps[2].parse().ok();
    rest = rest.replace(&full, " ");
    season = s;
    episode = e;
  }

  // Lift parenthesized/bracketed release years before stripping bracketed
  // release metadata (`[1080p]`, `(BluRay)`, `{RBG}`).
  let mut paren_year: Option<i16> = None;
  if let Some(caps) = YEAR_IN_PARENS.captures(&rest) {
    let full = caps.get(0).unwrap().as_str().to_string();
    paren_year = full[1..5].parse().ok();
    rest = rest.replace(&full, TAG_SENTINEL);
  }

  // Replace multi-word / dotted release tags before dots become spaces.
  rest = COMPOUND_RELEASE_TAG
    .replace_all(&rest, TAG_SENTINEL)
    .into_owned();
  rest = rest.replace('.', " ");

  // Bracketed/braced groups ([BluRay], {Group}) are noise once the IMDb id
  // and year above have been lifted out of them.
  rest = BRACKET_GROUP.replace_all(&rest, " ").into_owned();

  let (year, rest) = if paren_year.is_some() {
    (paren_year, rest)
  } else {
    take_year(rest)
  };

  ParsedName {
    title: clean_title(&rest),
    year,
    season,
    episode,
    imdb_id,
  }
}

/// Convenience: parse the file name of a path (extension ignored).
pub fn parse_file_name(path: &Path) -> ParsedName {
  let stem = path
    .file_stem()
    .map(|s| s.to_string_lossy().into_owned())
    .unwrap_or_default();
  parse(&stem)
}

/// A year counts when it sits in parentheses/brackets, or when a release
/// tag (1080p, BluRay, …) or `-GROUP` follows it — `Blade.Runner.2049.1080p`
/// keeps 2049 as part of the title when nothing marks it as a release year,
/// and a bare trailing year (`Some Movie 2019`) is taken as the year.
fn take_year(text: String) -> (Option<i16>, String) {
  let mut chosen: Option<(i16, usize, usize, bool)> = None; // year, match start, match end, strip_after
  for caps in YEAR.captures_iter(&text) {
    let m = caps.get(0).unwrap();
    let year: i16 = match caps[0].parse() {
      Ok(y) => y,
      Err(_) => continue,
    };
    let after = text[m.end()..].trim_start();
    let followed_by_tag = after.split_whitespace().next().is_some_and(is_quality_token);
    let followed_by_group = after.starts_with('-');
    let is_trailing = after.is_empty();
    if followed_by_tag || followed_by_group {
      chosen = Some((year, m.start(), m.end(), followed_by_group));
      break;
    }
    if is_trailing {
      chosen = Some((year, m.start(), m.end(), false));
    }
  }
  match chosen {
    Some((year, start, end, strip_after)) => {
      let mut rest = text;
      if strip_after {
        rest.truncate(start);
      } else {
        rest.replace_range(start..end, TAG_SENTINEL);
      }
      (Some(year), rest)
    }
    None => (None, text),
  }
}

fn is_quality_token(token: &str) -> bool {
  if token == TAG_SENTINEL.trim() {
    return true;
  }
  let lower = token.to_lowercase();
  // Release names append the group to the codec tag: "x264-GROUP".
  let head = lower.split('-').next().unwrap_or(&lower);
  QUALITY_TOKENS.contains(&lower.as_str()) || QUALITY_TOKENS.contains(&head)
}

/// The title ends at the first release tag; anything after it (codec, group,
/// source) is naming noise, not title.
fn clean_title(text: &str) -> String {
  let tokens: Vec<&str> = text.split_whitespace().collect();
  let cut = tokens.iter().position(|t| is_quality_token(t)).unwrap_or(tokens.len());
  tokens[..cut].join(" ").trim().to_string()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn scene_name_with_year_and_tags() {
    assert_eq!(
      parse("The.Matrix.1999.1080p.BluRay.x264-GROUP"),
      ParsedName {
        title: "The Matrix".into(),
        year: Some(1999),
        ..Default::default()
      }
    );
  }

  #[test]
  fn episode_markers() {
    let parsed = parse("Breaking.Bad.S03E07.720p.WEB-DL");
    assert_eq!(parsed.title, "Breaking Bad");
    assert_eq!((parsed.season, parsed.episode), (Some(3), Some(7)));

    // 1x02 style, and the marker is removed from the middle of the title.
    let parsed = parse("show_name_1x02_the_payback");
    assert_eq!(parsed.title, "show name the payback");
    assert_eq!((parsed.season, parsed.episode), (Some(1), Some(2)));
  }

  #[test]
  fn year_in_brackets_and_imdb_id() {
    let parsed = parse("[tt0137523] Fight.Club.1999.1080p.BluRay");
    assert_eq!(parsed.imdb_id.as_deref(), Some("tt0137523"));
    assert_eq!(parsed.title, "Fight Club");
    assert_eq!(parsed.year, Some(1999));
  }

  #[test]
  fn imdb_id_is_case_insensitive_and_normalized() {
    assert_eq!(parse("Movie.TT0137523.x264").imdb_id.as_deref(), Some("tt0137523"));
  }

  #[test]
  fn trailing_year_is_the_release_year() {
    assert_eq!(
      parse("Some.Movie.2019"),
      ParsedName {
        title: "Some Movie".into(),
        year: Some(2019),
        ..Default::default()
      }
    );
  }

  #[test]
  fn numeric_title_keeps_its_number() {
    // 2049 here is followed by a quality tag but is part of the title; the
    // best-effort parser may read it as a year — documented trade-off. A
    // number with no year shape (2001) must stay in the title.
    let parsed = parse("2001.A.Space.Odyssey.1080p.BluRay");
    assert_eq!(parsed.title, "2001 A Space Odyssey");
    assert_eq!(parsed.year, None);
  }

  #[test]
  fn bare_name_has_only_a_title() {
    assert_eq!(
      parse("Home.Video"),
      ParsedName {
        title: "Home Video".into(),
        ..Default::default()
      }
    );
  }

  #[test]
  fn is_episode_needs_both_season_and_episode() {
    assert!(parse("Breaking.Bad.S03E07.720p").is_episode());
    assert!(parse("show_1x02_payback").is_episode());
    assert!(!parse("The.Matrix.1999.1080p").is_episode());
    // Half a pair is not an episode: don't guess.
    assert!(!parse("Season.3.Episode").is_episode());
  }

  #[test]
  fn parse_file_name_ignores_extension() {
    assert_eq!(
      parse_file_name(Path::new("/imports/Dune.Part.Two.2024.2160p.mkv")),
      ParsedName {
        title: "Dune Part Two".into(),
        year: Some(2024),
        ..Default::default()
      }
    );
  }

  #[test]
  fn real_world_scene_and_p2p_releases() {
    assert_eq!(
      parse_file_name(Path::new(
        "/incoming/The Lego Movie 2 The Second Part 2019 1080p BluRay x265-RBG.mp4"
      )),
      ParsedName {
        title: "The Lego Movie 2 The Second Part".into(),
        year: Some(2019),
        ..Default::default()
      }
    );

    assert_eq!(
      parse("Spider-Man.No.Way.Home.2021.2160p.WEB-DL.DDP5.1.Atmos.DV.HDR10.H.265-CMRG"),
      ParsedName {
        title: "Spider-Man No Way Home".into(),
        year: Some(2021),
        ..Default::default()
      }
    );

    // Common words in titles like "Max" or "Real" must not be truncated.
    assert_eq!(
      parse("Mad.Max.Fury.Road.2015.1080p.BluRay.x264-SPARKS"),
      ParsedName {
        title: "Mad Max Fury Road".into(),
        year: Some(2015),
        ..Default::default()
      }
    );

    assert_eq!(
      parse("Blade.Runner.1982.Directors.Cut.2160p.UHD.BluRay.REMUX.TrueHD.7.1.Atmos-FGT"),
      ParsedName {
        title: "Blade Runner".into(),
        year: Some(1982),
        ..Default::default()
      }
    );

    assert_eq!(
      parse("Movie.Name.(2020).[1080p].H.264-GROUP"),
      ParsedName {
        title: "Movie Name".into(),
        year: Some(2020),
        ..Default::default()
      }
    );

    assert_eq!(
      parse("Some.Movie.2019-RBG"),
      ParsedName {
        title: "Some Movie".into(),
        year: Some(2019),
        ..Default::default()
      }
    );
  }
}
