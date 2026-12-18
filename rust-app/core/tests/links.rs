#![cfg(feature = "storage")]

use std::fs;

use loreforge_core::{
    links::{resolve, ArticleSummary, Resolution},
    markdown,
    workspace::Workspaces,
    Article,
};

fn article(id: &str, body: &str) -> Article {
    Article {
        id: id.into(),
        body: body.into(),
    }
}

#[test]
fn resolved_links_backlinks_and_aliases_follow_disk_moves() {
    let data = tempfile::tempdir().unwrap();
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    world
        .save(
            article(
                "a",
                "# First\n\n[[Capital City|home]] [[capital]] [[slug:capital|old slug]]",
            ),
            None,
        )
        .unwrap();
    world
        .save(article("capital", "# Capital City\n\n[[First]]"), None)
        .unwrap();
    let stable = world.atlas_bind_article("capital").unwrap();
    let original = world.article("capital").unwrap();
    assert_eq!(world.backlinks("capital").unwrap(), ["a"]);
    assert_eq!(world.backlinks("a").unwrap(), ["capital"]);
    assert!(world
        .rename_article("capital", "a", original.body.clone())
        .is_err());
    assert!(world
        .rename_article("capital", "uon", "stale content".into())
        .is_err());
    world
        .rename_article("capital", "uon", original.body)
        .unwrap();
    assert!(world.article("capital").is_err());
    assert_eq!(world.atlas_article_slug(&stable).unwrap(), "uon");
    assert_eq!(world.backlinks("uon").unwrap(), ["a"]);
    assert_eq!(world.backlinks("a").unwrap(), ["uon"]);

    let catalog = world.article_catalog().unwrap();
    assert!(matches!(resolve("capital", &catalog), Resolution::Found(a) if a.id == "uon"));
    assert!(
        matches!(resolve(&format!("id:{stable}"), &catalog), Resolution::Found(a) if a.id == "uon")
    );
    assert_eq!(
        markdown::render_with_catalog(&world.article("a").unwrap().body, &catalog)
            .html
            .matches("wiki-link resolved")
            .count(),
        3
    );

    let folder = data.path().join("world/articles");
    fs::rename(folder.join("uon.md"), folder.join("moved.md")).unwrap();
    world.refresh().unwrap();
    assert_eq!(world.backlinks("moved").unwrap(), ["a"]);
    assert_eq!(world.atlas_article_slug(&stable).unwrap(), "moved");
    fs::remove_file(folder.join("moved.md")).unwrap();
    world.refresh().unwrap();
    assert!(world.atlas_article_slug(&stable).is_err());
    assert_eq!(
        resolve("Capital City", &world.article_catalog().unwrap()),
        Resolution::Missing
    );
    assert!(markdown::render_with_catalog(
        &world.article("a").unwrap().body,
        &world.article_catalog().unwrap()
    )
    .html
    .contains("wiki-link unresolved"));
}

#[test]
fn duplicates_never_produce_arbitrary_backlinks() {
    let data = tempfile::tempdir().unwrap();
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    world.save(article("a", "# Same Title"), None).unwrap();
    world.save(article("b", "# Same Title"), None).unwrap();
    world
        .save(article("c", "[[Same Title]] [[slug:a|specific]]"), None)
        .unwrap();
    assert_eq!(world.backlinks("a").unwrap(), ["c"]);
    assert!(world.backlinks("b").unwrap().is_empty());
    let catalog = world.article_catalog().unwrap();
    let html =
        markdown::render_with_catalog("[[Same Title]] [[Missing]] [[slug:a|A]]", &catalog).html;
    assert!(html.contains("wiki-link ambiguous"));
    assert!(html.contains("wiki-link unresolved"));
    assert!(html.contains("wiki-link resolved"));
}

#[test]
fn preview_has_safe_hover_text_and_mentions_exclude_wikilinks() {
    let catalog = [ArticleSummary::from_markdown(
        "uon",
        "# Uön\n\nA \"quoted\" city & capital",
    )];
    let page = markdown::render_with_catalog("[[Uön|city]] and [[Other Place]]", &catalog);
    assert!(page.html.contains("wiki-link resolved"));
    assert!(page.html.contains("&quot;quoted&quot;"));
    assert!(page.html.contains("&amp; capital"));
    assert!(page.html.contains("wiki-link unresolved"));
    assert!(loreforge_core::links::mentions(
        &markdown::prose("[[Uön]] `Uön`\n\n```\nUön\n```"),
        "a",
        &catalog
    )
    .is_empty());
    assert_eq!(
        loreforge_core::links::mentions(&markdown::prose("Uön is cold."), "a", &catalog)
            .into_iter()
            .collect::<Vec<_>>(),
        ["uon"]
    );
    assert!(
        !markdown::render_with_catalog("<a href='javascript:alert(1)'>bad</a>", &catalog)
            .html
            .contains("<a href")
    );
}

#[test]
fn title_changes_preserve_the_old_name_and_escaped_links_are_not_indexed() {
    let data = tempfile::tempdir().unwrap();
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    world.save(article("city", "# Old City"), None).unwrap();
    world
        .save(article("notes", "[[Old City]] and \\[[Not a link]]"), None)
        .unwrap();
    world
        .save(article("city", "# New City"), Some("# Old City".into()))
        .unwrap();
    let catalog = world.article_catalog().unwrap();
    assert!(matches!(resolve("Old City", &catalog), Resolution::Found(a) if a.id == "city"));
    assert_eq!(world.backlinks("city").unwrap(), ["notes"]);
    assert!(!markdown::render(&world.article("notes").unwrap().body)
        .targets
        .contains("Not a link"));
}
