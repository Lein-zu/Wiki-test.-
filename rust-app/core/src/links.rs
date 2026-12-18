//! Portable article names and resolution, shared by the native index and WASM.
use std::collections::{BTreeMap, BTreeSet};

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};

use crate::{atlas, valid_id};

const ALIAS_PREFIX: &str = "<!-- loreforge-alias: ";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticleSummary {
    pub id: String,
    pub title: String,
    pub aliases: Vec<String>,
    pub stable: Option<String>,
    pub excerpt: String,
}

pub fn valid_target(name: &str) -> bool {
    !name.trim().is_empty()
        && name.len() <= 512
        && !name.contains("-->")
        && !name
            .chars()
            .any(|c| c.is_control() || "[]|/\\<>".contains(c))
}

pub fn alias(line: &str) -> Option<&str> {
    let name = line.strip_prefix(ALIAS_PREFIX)?.strip_suffix(" -->")?;
    valid_target(name).then_some(name)
}

pub fn with_alias(body: &str, name: &str) -> String {
    if !valid_target(name) || body.lines().any(|line| alias(line) == Some(name)) {
        return body.to_owned();
    }
    format!("{body}\n\n{ALIAS_PREFIX}{name} -->\n")
}

pub fn without_aliases(body: &str) -> String {
    body.split_inclusive('\n')
        .filter(|line| alias(line.trim_end_matches(['\r', '\n'])).is_none())
        .collect()
}

impl ArticleSummary {
    pub fn from_markdown(id: &str, body: &str) -> Self {
        let mut title = String::new();
        let mut in_heading = false;
        let mut excerpt = String::new();
        for event in Parser::new(body) {
            match event {
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H1,
                    ..
                }) if title.is_empty() => {
                    in_heading = true;
                }
                Event::End(TagEnd::Heading(_)) => in_heading = false,
                Event::Text(text) | Event::Code(text) => {
                    if in_heading {
                        title.push_str(&text);
                    }
                    if excerpt.chars().count() < 240 {
                        if !excerpt.is_empty() {
                            excerpt.push(' ');
                        }
                        excerpt.extend(text.chars().take(240));
                    }
                }
                _ => {}
            }
        }
        let title = title.trim();
        Self {
            id: id.to_owned(),
            title: if title.is_empty() {
                id.to_owned()
            } else {
                title.to_owned()
            },
            aliases: body.lines().filter_map(alias).map(str::to_owned).collect(),
            stable: if atlas::article_ids(body).count() == 1 {
                atlas::article_id(body).map(str::to_owned)
            } else {
                None
            },
            excerpt: excerpt.chars().take(240).collect(),
        }
    }

    pub fn reference(&self) -> String {
        if let Some(stable) = &self.stable {
            format!("id:{stable}")
        } else {
            format!("slug:{}", self.id)
        }
    }

    pub fn matches(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        std::iter::once(&self.id)
            .chain(std::iter::once(&self.title))
            .chain(&self.aliases)
            .any(|name| name.to_lowercase().contains(&query))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Resolution<'a> {
    Found(&'a ArticleSummary),
    Missing,
    Ambiguous,
}

/// A disposable lookup derived from the catalog. None means multiple distinct
/// articles claim a key, never that the first one wins.
pub struct Resolver<'a> {
    names: BTreeMap<(u8, String), Option<&'a ArticleSummary>>,
}

impl<'a> Resolver<'a> {
    pub fn new(articles: &'a [ArticleSummary]) -> Self {
        let mut names = BTreeMap::<(u8, String), Option<&ArticleSummary>>::new();
        for article in articles {
            let mut insert = |kind, key: String| {
                names
                    .entry((kind, key))
                    .and_modify(|value| {
                        if value.is_some_and(|old| old.id != article.id) {
                            *value = None;
                        }
                    })
                    .or_insert(Some(article));
            };
            insert(1, article.id.clone());
            if let Some(stable) = &article.stable {
                insert(2, stable.clone());
            }
            for alias in &article.aliases {
                insert(1, alias.clone());
            }
            for name in std::iter::once(&article.id)
                .chain(std::iter::once(&article.title))
                .chain(&article.aliases)
            {
                insert(0, name.to_lowercase());
            }
        }
        Self { names }
    }

    pub fn resolve(&self, target: &str) -> Resolution<'a> {
        let target = target.trim();
        let key = if let Some(stable) = target.strip_prefix("id:") {
            (2, stable.to_owned())
        } else if let Some(slug) = target.strip_prefix("slug:") {
            (1, slug.to_owned())
        } else {
            (0, target.to_lowercase())
        };
        match self.names.get(&key) {
            Some(Some(article)) => Resolution::Found(article),
            Some(None) => Resolution::Ambiguous,
            None => Resolution::Missing,
        }
    }
}

pub fn resolve<'a>(target: &str, articles: &'a [ArticleSummary]) -> Resolution<'a> {
    Resolver::new(articles).resolve(target)
}

/// A conservative suggested filename; never overwrite another article.
pub fn suggested_slug(target: &str) -> Option<String> {
    if target.starts_with("id:") {
        return None;
    }
    let target = target.strip_prefix("slug:").unwrap_or(target);
    let mut slug = String::new();
    for c in target.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-').chars().take(100).collect::<String>();
    valid_id(&slug).then_some(slug)
}

/// Return unambiguous mentions, excluding explicit links and code (parser supplies
/// only ordinary prose). A word boundary avoids matching "Uon" inside "Uonish".
pub fn mentions(prose: &str, source: &str, articles: &[ArticleSummary]) -> BTreeSet<String> {
    let prose = prose.to_lowercase();
    let resolver = Resolver::new(articles);
    let word = |c: char| c.is_alphanumeric() || c == '_';
    articles
        .iter()
        .filter(|article| article.id != source)
        .filter(|article| {
            std::iter::once(&article.title)
                .chain(std::iter::once(&article.id))
                .chain(&article.aliases)
                .any(|name| {
                    let needle = name.to_lowercase();
                    !needle.is_empty()
                        && prose.match_indices(&needle).any(|(start, matched)| {
                            !prose[..start].chars().next_back().is_some_and(word)
                                && !prose[start + matched.len()..].chars().next().is_some_and(word)
                        })
                        && matches!(resolver.resolve(name), Resolution::Found(found) if found.id == article.id)
                })
        })
        .map(|article| article.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_aliases_and_duplicates_are_resolved_without_guessing() {
        let a = ArticleSummary::from_markdown("a", "# Old City\n\n<!-- loreforge-alias: Uön -->");
        let b = ArticleSummary::from_markdown("b", "# Old City");
        let catalog = [a, b];
        assert_eq!(resolve("Old City", &catalog), Resolution::Ambiguous);
        assert!(matches!(resolve("uön", &catalog), Resolution::Found(a) if a.id == "a"));
        assert!(matches!(resolve("slug:b", &catalog), Resolution::Found(b) if b.id == "b"));
        assert_eq!(resolve("deleted", &catalog), Resolution::Missing);
        assert_eq!(
            mentions("Uön and Uönish", "b", &catalog),
            BTreeSet::from(["a".into()])
        );
        assert!(mentions("Uönish", "b", &catalog).is_empty());
    }
}
