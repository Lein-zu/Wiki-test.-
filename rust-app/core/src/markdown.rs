use std::collections::BTreeSet;

use pulldown_cmark::{html, CowStr, Event, LinkType, Options, Parser, Tag, TagEnd};

use crate::valid_id;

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

fn parse(source: &str) -> (Vec<Event<'_>>, BTreeSet<String>) {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM;
    let mut rendered = Vec::new();
    let mut targets = BTreeSet::new();
    let mut text = String::new();
    let mut image_depth = 0;
    let mut active_link = None;
    for event in Parser::new_ext(source, options) {
        if let Event::Text(piece) = &event {
            if active_link.is_none() && image_depth == 0 {
                text.push_str(piece);
                continue;
            }
        }
        if !text.is_empty() {
            wiki_text(&text, &mut rendered, &mut targets);
            text.clear();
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
            Event::Start(Tag::Link { dest_url, .. }) => {
                let internal = dest_url
                    .strip_prefix("./")
                    .unwrap_or(&dest_url)
                    .strip_suffix(".md")
                    .filter(|id| valid_id(id));
                active_link = Some(internal.is_some());
                if let Some(id) = internal {
                    rendered.push(link(id, &mut targets));
                }
            }
            Event::End(TagEnd::Link) => {
                if active_link.take() == Some(true) {
                    rendered.push(event);
                }
            }
            Event::Html(raw) | Event::InlineHtml(raw) => {
                if crate::atlas::article_id(raw.trim()).is_none() || raw.trim().lines().count() != 1
                {
                    rendered.push(Event::Text(raw));
                }
            }
            // Fenced and indented code use Text events, so pass their blocks through untouched.
            Event::Start(Tag::CodeBlock(_)) => {
                active_link = Some(false);
                rendered.push(event);
            }
            Event::End(TagEnd::CodeBlock) => {
                active_link = None;
                rendered.push(event);
            }
            _ => rendered.push(event),
        }
    }
    wiki_text(&text, &mut rendered, &mut targets);
    (rendered, targets)
}

fn link<'a>(id: &str, targets: &mut BTreeSet<String>) -> Event<'a> {
    targets.insert(id.to_owned());
    Event::Start(Tag::Link {
        link_type: LinkType::Inline,
        dest_url: CowStr::from(format!("{ARTICLE_FRAGMENT}{id}")),
        title: CowStr::from(""),
        id: CowStr::from(""),
    })
}

fn wiki_text<'a>(mut text: &str, output: &mut Vec<Event<'a>>, targets: &mut BTreeSet<String>) {
    while let Some((before, tail)) = text.split_once("[[") {
        let Some((target, after)) = tail.split_once("]]") else {
            break;
        };
        let (id, label) = target.split_once('|').unwrap_or((target, target));
        let id = id.trim();
        if !valid_id(id) || label.trim().is_empty() {
            // Consume only the opener so a subsequent, valid link can still match.
            let opener_end = before.len() + 2;
            output.push(Event::Text(text[..opener_end].to_owned().into()));
            text = &text[opener_end..];
            continue;
        }
        output.push(Event::Text(before.to_owned().into()));
        output.push(link(id, targets));
        output.push(Event::Text(label.trim().to_owned().into()));
        output.push(Event::End(TagEnd::Link));
        text = after;
    }
    if !text.is_empty() {
        output.push(Event::Text(text.to_owned().into()));
    }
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
            BTreeSet::from(["uon".into(), "vafige".into()])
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
