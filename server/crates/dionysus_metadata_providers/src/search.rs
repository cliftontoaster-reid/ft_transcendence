//! Query fallbacks for provider searches. A scene-style filename rarely
//! matches a provider's exact title and year, so a lookup tries progressively
//! looser queries instead of giving up on its first empty result.

use dionysus_metadata_model::MediaQuery;

/// Queries to try in order: exact, then year-less, then a title with article
/// and punctuation removed. Duplicates are dropped so a provider is never
/// asked the same question twice.
pub(crate) fn query_variants(query: &MediaQuery) -> Vec<MediaQuery> {
  let mut variants: Vec<MediaQuery> = Vec::new();
  let mut push = |candidate: MediaQuery| {
    if !variants.contains(&candidate) {
      variants.push(candidate);
    }
  };

  push(query.clone());
  push(MediaQuery {
    year: None,
    ..query.clone()
  });
  let normalized = normalized_title(&query.title);
  if !normalized.is_empty() {
    push(MediaQuery {
      title: normalized,
      year: None,
      ..query.clone()
    });
  }
  variants
}

fn normalized_title(title: &str) -> String {
  let collapsed = title
    .split_whitespace()
    .map(|word| word.trim_matches(|c: char| matches!(c, ':' | '.' | '-' | ',')))
    .filter(|word| !word.is_empty())
    .collect::<Vec<_>>()
    .join(" ");
  let lower = collapsed.to_lowercase();
  ["the ", "a ", "an "]
    .into_iter()
    .find(|article| lower.starts_with(article))
    .map(|article| collapsed[article.len()..].trim().to_string())
    .unwrap_or(collapsed)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn variants_relax_year_then_title() {
    let query = MediaQuery {
      title: "The Lego Movie 2 The Second Part".into(),
      year: Some(2019),
      ..Default::default()
    };
    let variants = query_variants(&query);
    assert_eq!(variants.len(), 3);
    assert_eq!(variants[0], query);
    assert_eq!(variants[1].year, None);
    assert_eq!(variants[1].title, query.title);
    assert_eq!(variants[2].year, None);
    assert_eq!(variants[2].title, "Lego Movie 2 The Second Part");
  }

  #[test]
  fn variants_deduplicate_when_nothing_can_be_relaxed() {
    let query = MediaQuery {
      title: "Klaus".into(),
      year: Some(2019),
      ..Default::default()
    };
    assert_eq!(query_variants(&query).len(), 2);
  }

  #[test]
  fn normalized_title_keeps_hyphens_inside_words() {
    assert_eq!(
      normalized_title("Spider-Man: No Way Home"),
      "Spider-Man No Way Home"
    );
    assert_eq!(normalized_title("The Matrix"), "Matrix");
  }
}
