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
        && name.trim().strip_prefix("id:").is_none_or(atlas::stable_id)
        && name.trim().strip_prefix("slug:").is_none_or(valid_id)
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

// Only standalone HTML comments can carry identity. Fenced examples,
// indented code, inline code and quoted Markdown stay part of the prose.
fn marker_ranges(body: &str, prefix: &str) -> Vec<std::ops::Range<usize>> {
    if !body.contains(prefix) {
        return Vec::new();
    }
    Parser::new(body)
        .into_offset_iter()
        .filter_map(|(event, range)| {
            if !matches!(event, Event::Html(_))
                || (range.start != 0 && body.as_bytes()[range.start - 1] != b'\n')
            {
                return None;
            }
            let line = body[range.clone()].trim_end_matches(['\r', '\n']);
            (line.starts_with(prefix) && !line.contains('\n')).then_some(range)
        })
        .collect()
}

pub(crate) fn markers<'a>(body: &'a str, prefix: &str) -> impl DoubleEndedIterator<Item = &'a str> {
    marker_ranges(body, prefix)
        .into_iter()
        .map(|range| body[range].trim_end_matches(['\r', '\n']))
}

pub(crate) fn strip_markers(body: &str, prefix: &str, parse: fn(&str) -> Option<&str>) -> String {
    let mut result = String::with_capacity(body.len());
    let mut previous = 0;
    for range in marker_ranges(body, prefix) {
        if parse(body[range.clone()].trim_end_matches(['\r', '\n'])).is_some() {
            result.push_str(&body[previous..range.start]);
            previous = range.end;
        }
    }
    result.push_str(&body[previous..]);
    result
}

pub fn has_alias(body: &str, name: &str) -> bool {
    markers(body, ALIAS_PREFIX).any(|line| alias(line) == Some(name))
}

pub fn with_alias(body: &str, name: &str) -> String {
    if !valid_target(name) || has_alias(body, name) {
        return body.to_owned();
    }
    format!("{body}\n\n{ALIAS_PREFIX}{name} -->\n")
}

pub fn without_aliases(body: &str) -> String {
    strip_markers(body, ALIAS_PREFIX, alias)
}

impl ArticleSummary {
    pub fn from_markdown(id: &str, body: &str) -> Self {
        let mut title = String::new();
        let mut in_heading = false;
        let mut excerpt = String::new();
        let prose = crate::metadata::split(body).map_or(body, |(_, prose)| prose);
        for event in Parser::new(prose) {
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
        let mut ids = atlas::article_ids(body);
        let stable = ids
            .next()
            .filter(|_| ids.next().is_none())
            .map(str::to_owned);
        Self {
            id: id.to_owned(),
            title: if title.is_empty() {
                id.to_owned()
            } else {
                title.to_owned()
            },
            aliases: markers(body, ALIAS_PREFIX)
                .filter_map(alias)
                .map(str::to_owned)
                .collect(),
            stable,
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
        self.matches_lowercase(&query.to_lowercase())
    }

    fn matches_lowercase(&self, query: &str) -> bool {
        std::iter::once(&self.id)
            .chain(std::iter::once(&self.title))
            .chain(&self.aliases)
            .any(|name| name.to_lowercase().contains(query))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Resolution<'a> {
    Found(&'a ArticleSummary),
    Missing,
    Ambiguous,
}

// Names fold case, while explicit slugs and stable IDs are exact. Use the
// same keys for preview resolution and the reverse SQLite projection.
pub(crate) fn lookup_key(target: &str) -> String {
    let target = target.trim();
    if target.starts_with("id:") || target.starts_with("slug:") {
        target.to_owned()
    } else {
        format!("name:{}", target.to_lowercase())
    }
}

impl ArticleSummary {
    pub(crate) fn keys(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(&self.id)
            .chain(&self.aliases)
            .map(|id| format!("slug:{id}"))
            .chain(self.stable.iter().map(|id| format!("id:{id}")))
            .chain(
                std::iter::once(&self.id)
                    .chain(std::iter::once(&self.title))
                    .chain(&self.aliases)
                    .map(|name| format!("name:{}", name.to_lowercase())),
            )
    }
}

/// An owned lookup for repeated previews. Rebuild only when the catalog changes.
#[derive(Default, PartialEq)]
pub struct Lookup {
    articles: Vec<ArticleSummary>,
    names: BTreeMap<String, Option<usize>>,
}
impl Lookup {
    pub fn suggestions(&self, query: &str) -> impl Iterator<Item = &ArticleSummary> {
        let lower = query.to_lowercase();
        self.iter()
            .filter(move |a| a.matches_lowercase(&lower))
            .take(12)
    }
    pub fn iter(&self) -> std::slice::Iter<'_, ArticleSummary> {
        self.articles.iter()
    }
    pub fn new(articles: Vec<ArticleSummary>) -> Self {
        Self {
            names: Self::index(&articles),
            articles,
        }
    }
    fn index(articles: &[ArticleSummary]) -> BTreeMap<String, Option<usize>> {
        let mut names = BTreeMap::<String, Option<usize>>::new();
        for (i, article) in articles.iter().enumerate() {
            for key in article.keys() {
                names
                    .entry(key)
                    .and_modify(|old| {
                        if old.is_some_and(|n| articles[n].id != article.id) {
                            *old = None
                        }
                    })
                    .or_insert(Some(i));
            }
        }
        names
    }
    pub fn resolver(&self) -> Resolver<'_> {
        Resolver {
            articles: &self.articles,
            names: std::borrow::Cow::Borrowed(&self.names),
        }
    }
}

pub struct Resolver<'a> {
    articles: &'a [ArticleSummary],
    names: std::borrow::Cow<'a, BTreeMap<String, Option<usize>>>,
}
impl<'a> Resolver<'a> {
    pub fn new(articles: &'a [ArticleSummary]) -> Self {
        Self {
            articles,
            names: std::borrow::Cow::Owned(Lookup::index(articles)),
        }
    }
    pub fn resolve(&self, target: &str) -> Resolution<'a> {
        match self.names.get(&lookup_key(target)) {
            Some(Some(i)) => Resolution::Found(&self.articles[*i]),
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
    mentions_with_resolver(prose, source, &Resolver::new(articles))
}
pub fn mentions_with_resolver(
    prose: &str,
    source: &str,
    resolver: &Resolver<'_>,
) -> BTreeSet<String> {
    let articles = resolver.articles;
    let prose = prose.to_lowercase();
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
