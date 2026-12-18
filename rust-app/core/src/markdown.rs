use std::collections::BTreeSet;

use pulldown_cmark::{html, CowStr, Event, LinkType, Options, Parser, Tag, TagEnd};

use crate::{
    links::{self, ArticleSummary, Resolution},
    valid_id,
};

#[derive(Debug)]
pub struct Markdown {
    pub html: String,
    pub targets: BTreeSet<String>,
}

const ARTICLE_FRAGMENT: &str = "#article/";

pub fn article_link(href: &str) -> Option<&str> {
    href.strip_prefix(ARTICLE_FRAGMENT)
        .filter(|id| valid_id(id))
}

pub fn target_from_href(href: &str) -> Option<String> {
    if let Some(id) = article_link(href) {
        return Some(id.to_owned());
    }
    let encoded = href.strip_prefix("#wiki/")?;
    if !encoded.len().is_multiple_of(2) || !encoded.is_ascii() || encoded.len() > 1024 {
        return None;
    }
    let bytes = (0..encoded.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&encoded[i..i + 2], 16))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    String::from_utf8(bytes)
        .ok()
        .filter(|name| links::valid_target(name))
}

fn href(target: &str) -> String {
    if valid_id(target) {
        format!("{ARTICLE_FRAGMENT}{target}")
    } else {
        use std::fmt::Write;
        let mut encoded = String::from("#wiki/");
        for b in target.bytes() {
            let _ = write!(encoded, "{b:02x}");
        }
        encoded
    }
}

fn escape_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn render_with_catalog(source: &str, catalog: &[ArticleSummary]) -> Markdown {
    render_with_resolver(source, &links::Resolver::new(catalog))
}
pub fn render_with_resolver(source: &str, resolver: &links::Resolver<'_>) -> Markdown {
    let (events, targets) = parse(source);
    let events = events.into_iter().map(|event| {
        if let Event::Start(Tag::Link { ref dest_url, .. }) = event {
            if let Some(target) = target_from_href(dest_url) {
                let (class, title) = match resolver.resolve(&target) {
                    Resolution::Found(article) => (
                        "resolved",
                        format!("{} — {}", article.title, article.excerpt),
                    ),
                    Resolution::Missing => ("unresolved", format!("Missing article: {target}")),
                    Resolution::Ambiguous => (
                        "ambiguous",
                        format!("Ambiguous article: {target}; choose a specific slug"),
                    ),
                };
                return Event::Html(
                    format!(
                        "<a class=\"wiki-link {class}\" href=\"{}\" title=\"{}\">",
                        escape_attribute(dest_url),
                        escape_attribute(&title)
                    )
                    .into(),
                );
            }
        }
        event
    });
    let mut html = String::new();
    html::push_html(&mut html, events);
    Markdown { html, targets }
}

/// Ordinary text only, for unlinked-mention detection.
pub fn prose(source: &str) -> String {
    let mut result = String::new();
    let mut excluded = false;
    for event in parse(source).0 {
        match event {
            Event::Start(Tag::Link { .. } | Tag::CodeBlock(_)) => excluded = true,
            Event::End(TagEnd::Link | TagEnd::CodeBlock) => excluded = false,
            Event::Text(text) if !excluded => {
                result.push_str(&text);
                result.push(' ');
            }
            _ => {}
        }
    }
    result
}

pub fn render(source: &str) -> Markdown {
    let (events, targets) = parse(source);
    let mut html = String::new();
    html::push_html(&mut html, events.into_iter());
    Markdown { html, targets }
}

#[cfg(feature = "storage")]
pub(crate) fn targets(source: &str) -> BTreeSet<String> {
    parse(source).1
}

/// Byte offsets refer to the textarea string, including any metadata prefix.
pub fn completion_range(value: &str, cursor: usize) -> Option<(usize, usize, String)> {
    let before = value.get(..cursor)?;
    let start = before.rfind("[[")?;
    let query = &before[start + 2..];
    if query.contains(['[', ']', '|', '\n', '\r'])
        || before[..start]
            .bytes()
            .rev()
            .take_while(|b| *b == b'\\')
            .count()
            % 2
            == 1
    {
        return None;
    }
    let (_, prose) = crate::metadata::split(value).ok()?;
    let offset = start.checked_sub(value.len() - prose.len())?;
    for (event, range) in Parser::new(prose).into_offset_iter() {
        if range.start > offset {
            break;
        }
        if range.contains(&offset)
            && matches!(
                event,
                Event::Code(_)
                    | Event::Html(_)
                    | Event::InlineHtml(_)
                    | Event::Start(Tag::CodeBlock(_) | Tag::Image { .. } | Tag::Link { .. })
            )
        {
            return None;
        }
    }
    let tail = &value[cursor..];
    let end = tail
        .find("]]")
        .filter(|pos| !tail[..*pos].contains(['[', ']', '\n', '\r']))
        .map_or(cursor, |pos| cursor + pos + 2);
    Some((start, end, query.to_owned()))
}

fn parse(source: &str) -> (Vec<Event<'_>>, BTreeSet<String>) {
    let source = crate::metadata::split(source).map_or(source, |(_, prose)| prose);
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM
        | Options::ENABLE_WIKILINKS;
    let mut rendered = Vec::new();
    let mut targets = BTreeSet::new();
    let mut image_depth = 0;
    let mut active_link = false;
    let mut invalid_wiki = false;
    for (event, range) in Parser::new_ext(source, options).into_offset_iter() {
        if invalid_wiki {
            if matches!(event, Event::End(TagEnd::Link)) {
                invalid_wiki = false;
            }
            continue;
        }
        match event {
            Event::Start(Tag::Image { .. }) => image_depth += 1,
            Event::End(TagEnd::Image) => image_depth -= 1,
            // Preserve image alt text without loading remote or local resources.
            event if image_depth > 0 => {
                if matches!(event, Event::Text(_) | Event::Code(_)) {
                    rendered.push(event);
                }
            }
            Event::Start(Tag::Link {
                link_type: LinkType::WikiLink { .. },
                dest_url,
                ..
            }) => {
                let target = dest_url.trim();
                if links::valid_target(target) {
                    active_link = true;
                    rendered.push(link(target, &mut targets));
                } else {
                    rendered.push(Event::Text(source[range].into()));
                    invalid_wiki = true;
                }
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                let internal = dest_url
                    .strip_prefix("./")
                    .unwrap_or(&dest_url)
                    .strip_suffix(".md")
                    .filter(|id| valid_id(id));
                active_link = internal.is_some();
                if let Some(id) = internal {
                    rendered.push(link(&format!("slug:{id}"), &mut targets));
                }
            }
            Event::End(TagEnd::Link) => {
                if std::mem::take(&mut active_link) {
                    rendered.push(event);
                }
            }
            Event::Html(raw) | Event::InlineHtml(raw) => {
                if (crate::atlas::marker_id(raw.trim()).is_none()
                    && links::alias(raw.trim()).is_none())
                    || raw.trim().lines().count() != 1
                {
                    rendered.push(Event::Text(raw));
                }
            }
            _ => rendered.push(event),
        }
    }
    (rendered, targets)
}

fn link<'a>(id: &str, targets: &mut BTreeSet<String>) -> Event<'a> {
    targets.insert(id.to_owned());
    Event::Start(Tag::Link {
        link_type: LinkType::Inline,
        dest_url: CowStr::from(href(id)),
        title: CowStr::from(""),
        id: CowStr::from(""),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_and_backlinks_share_the_same_links() {
        let page = render(
            "# Atlas\n\n[[vafige|Kingdom]] [City](./uon.md) [[vafige]]\n\n`[[inline]]`\n\n```\n[[code]]\n```\n\n[external](https://example.com/x.md) ![alt](https://example.com/img)",
        );
        assert_eq!(
            page.targets,
            BTreeSet::from(["slug:uon".into(), "vafige".into()])
        );
        assert!(page
            .html
            .contains("<a href=\"#article/vafige\">Kingdom</a>"));
        assert!(page.html.contains("<h1>Atlas</h1>"));
        assert!(page.html.contains("[[code]]"));
        assert!(page.html.contains("alt"));
        assert!(!page.html.contains("example.com"));
    }

    #[test]
    fn untrusted_markdown_cannot_emit_active_html() {
        let page = render(
            "<script>bad()</script>\n\n[click](javascript:bad) <img src=x onerror=bad> [[../bad]]",
        );
        assert!(page.html.contains("&lt;script&gt;"));
        assert!(page.html.contains("&lt;img"));
        assert!(!page.html.contains("<script"));
        assert!(!page.html.contains("href="));
        assert!(page.targets.is_empty());
    }
}
