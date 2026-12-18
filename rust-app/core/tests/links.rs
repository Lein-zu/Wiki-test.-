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

#[test]
fn code_examples_and_malformed_links_are_not_identities() {
    use loreforge_core::{atlas, links};
    let stable = "a".repeat(32);
    let example=format!("\u{feff}# Notes\n\n```md\n<!-- loreforge-id: {stable} -->\n<!-- loreforge-alias: Hidden -->\n```\n");
    let body = links::with_alias(&atlas::attach_article_id(&example, &stable), "Real");
    let summary = ArticleSummary::from_markdown("notes", &body);
    assert_eq!(summary.aliases, ["Real"]);
    assert_eq!(summary.stable.as_deref(), Some(stable.as_str()));
    let copy = links::without_aliases(&atlas::without_article_id(&body));
    assert!(copy.starts_with(&example));
    assert_eq!(atlas::article_id(&copy), None);
    assert!(
        markdown::render("[[id:broken]] [[slug:BAD]] [[slug:con]] [[unfinished")
            .targets
            .is_empty()
    );
    for input in [
        "\\[[Foo",
        "\n```\n[[Foo",
        "<!-- loreforge-metadata\n{\"a\":\"[[Foo\"}\n-->",
        "`[[Foo`",
    ] {
        assert!(
            markdown::completion_range(input, input.find("Foo").unwrap() + 3).is_none(),
            "{input}"
        );
    }
    let input = "🐚 [[Fén|a ferry]]";
    let (start, end, query) = markdown::completion_range(input, input.find('|').unwrap()).unwrap();
    assert_eq!(
        (&input[start..end], query.as_str()),
        ("[[Fén|a ferry]]", "Fén")
    );
}

#[test]
fn incremental_reverse_index_agrees_with_resolver_across_collisions() {
    let data = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(data.path()).unwrap();
    w.save(
        article("source", "[[UÖN]] [[uön]] [[slug:a]] [[source]]"),
        None,
    )
    .unwrap();
    w.save(article("a", "# Uön"), None).unwrap();
    w.save(article("b", "# uön"), None).unwrap();
    w.rename_article("a", "new-a", "# Uön".into()).unwrap();
    for (id, expected) in [("new-a", vec!["source"]), ("b", vec![]), ("source", vec![])] {
        assert_eq!(w.backlinks(id).unwrap(), expected);
    }
    w.save(article("a", "# Reused"), None).unwrap();
    assert!(w.backlinks("new-a").unwrap().is_empty());
    assert!(w.backlinks("a").unwrap().is_empty());
    w.refresh().unwrap();
    assert!(w.backlinks("new-a").unwrap().is_empty());
    assert!(w.backlinks("a").unwrap().is_empty());
}

#[test]
fn generated_backlinks_match_preview_resolution_before_and_after_rebuild() {
    use loreforge_core::links::Resolver;
    use std::collections::{BTreeMap, BTreeSet};
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _) = Workspaces::open(dir.path()).unwrap();
    // Uneven moduli create a mixture of collisions, unique names, missing
    // targets, self links, cycles and repeated sources without a random seed.
    for n in 0..48 {
        let slug = format!("port-{n}");
        let body=format!("# Île {}\n\n[[ÎLE {}]] [[slug:port-{}]] [[湾{}]] [[port-{n}]]\n\n<!-- loreforge-alias: 湾{} -->\n",n%31,(n*7)%37,(n+1)%48,(n*13)%47,n%41);
        app.save(article(&slug, &body), None).unwrap();
    }
    for n in (0..48).step_by(5) {
        let slug = format!("port-{n}");
        app.rename_article(
            &slug,
            &format!("port-new-{n}"),
            app.article(&slug).unwrap().body,
        )
        .unwrap();
    }
    let catalog = app.article_catalog().unwrap();
    let resolver = Resolver::new(&catalog);
    let mut expected = BTreeMap::new();
    for source in &catalog {
        let body = app.article(&source.id).unwrap().body;
        for target in markdown::render_with_resolver(&body, &resolver).targets {
            if let Resolution::Found(dest) = resolver.resolve(&target) {
                if dest.id != source.id {
                    expected
                        .entry(&dest.id)
                        .or_insert_with(BTreeSet::new)
                        .insert(source.id.clone());
                }
            }
        }
    }
    for rebuild in [false, true] {
        if rebuild {
            app.refresh().unwrap();
        }
        for item in &catalog {
            let found = app
                .backlinks(&item.id)
                .unwrap()
                .into_iter()
                .collect::<BTreeSet<_>>();
            assert_eq!(
                &found,
                expected.get(&item.id).unwrap_or(&BTreeSet::new()),
                "{}",
                item.id
            );
        }
    }
}
