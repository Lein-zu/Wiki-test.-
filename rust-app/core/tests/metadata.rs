#![cfg(feature = "storage")]
use std::{collections::BTreeSet, fs, process::Command};

use loreforge_core::{
    markdown,
    metadata::{self, ArticleMetadata, Filter, RegistryEdit, FILE},
    workspace::Workspaces,
    Article,
};
use serde_json::json;

// Avoid a concurrent fork of Git momentarily inheriting another test's Unix flock descriptor.
static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn new_tag(path: &str) -> RegistryEdit {
    RegistryEdit::Create {
        path: path.into(),
        color: "#123abc".into(),
    }
}
fn article(id: &str, body: &str) -> Article {
    Article {
        id: id.into(),
        body: body.into(),
    }
}

#[test]
fn hierarchy_merge_remove_and_bulk_survive_refresh_and_rename() {
    let _guard = TEST_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(dir.path()).unwrap();
    for id in ["a", "b", "c"] {
        w.save(article(id, &format!("# {id}")), None).unwrap();
    }
    let edit = |w: &mut Workspaces, edit| {
        let expected = w.metadata_index().unwrap().expected;
        w.edit_metadata_registry(expected, edit).unwrap();
    };
    edit(&mut w, new_tag("world"));
    edit(&mut w, new_tag("world/countries"));
    edit(&mut w, new_tag("politics"));
    let expected = w.metadata_index().unwrap().expected;
    w.bulk_tags(
        vec!["a".into(), "b".into()],
        "world/countries",
        true,
        expected.clone(),
    )
    .unwrap();
    w.bulk_tags(
        vec!["b".into(), "c".into()],
        "politics",
        true,
        expected.clone(),
    )
    .unwrap();
    let index = w.metadata_index().unwrap();
    let ids = w.search("").unwrap();
    let f = Filter {
        tags: BTreeSet::from(["world".into(), "politics".into()]),
        ..Default::default()
    };
    assert_eq!(metadata::filtered(&ids, &index, &f), ["b"]);
    assert_eq!(
        index
            .tag_index()
            .iter()
            .find(|(p, _)| p == "world")
            .unwrap()
            .1,
        2
    );
    edit(
        &mut w,
        RegistryEdit::Rename {
            id: "world".into(),
            path: "geography".into(),
        },
    );
    assert!(w
        .edit_metadata_registry(
            expected,
            RegistryEdit::Remove {
                id: "politics".into()
            }
        )
        .is_err());
    edit(
        &mut w,
        RegistryEdit::Merge {
            from: "world/countries".into(),
            into: "politics".into(),
        },
    );
    let old = w.article("a").unwrap();
    w.rename_article("a", "renamed", old.body).unwrap();
    w.refresh().unwrap();
    let index = w.metadata_index().unwrap();
    let f = Filter {
        tags: BTreeSet::from(["politics".into()]),
        ..Default::default()
    };
    assert_eq!(
        metadata::filtered(&w.search("").unwrap(), &index, &f),
        ["b", "c", "renamed"]
    );
    edit(
        &mut w,
        RegistryEdit::Remove {
            id: "politics".into(),
        },
    );
    edit(&mut w, new_tag("politics"));
    assert!(
        metadata::filtered(&w.search("").unwrap(), &w.metadata_index().unwrap(), &f).is_empty()
    );
    let saved = metadata::read(&w.article("renamed").unwrap().body).unwrap();
    assert!(saved.tags.contains("world/countries"));
    assert_eq!(
        w.metadata_index()
            .unwrap()
            .registry
            .active_tags()
            .iter()
            .find(|(_, p)| p == "politics")
            .unwrap()
            .0,
        "politics~2"
    );
}

#[test]
fn metadata_preserves_unknown_fields_prose_and_large_integers() {
    let _guard = TEST_LOCK.lock().unwrap();
    let body="<!-- loreforge-metadata\n{\"version\":1,\"extra_future\":{\"a\":1},\"properties\":{\"Future\":{\"type\":\"new_type\",\"value\":{\"preserve\":18446744073709551615}},\"Mass\":{\"type\":\"quantity\",\"value\":{\"amount\":3,\"unit\":\"kg\",\"future\":true},\"provenance\":\"test\"}}}\n-->\n# Story\r\nKeep prose.\r\n";
    let mut data = metadata::read(body).unwrap();
    metadata::set_property(
        &mut data,
        "Mass".into(),
        metadata::property_from_input("quantity", r#"{"amount":4,"unit":"kg"}"#).unwrap(),
    )
    .unwrap();
    metadata::set_property(
        &mut data,
        "Notes".into(),
        metadata::property_from_input("text", "--> [[not a link]]").unwrap(),
    )
    .unwrap();
    let updated = metadata::write(body, &data).unwrap();
    assert_eq!(
        metadata::split(&updated).unwrap().1,
        "# Story\r\nKeep prose.\r\n"
    );
    assert_eq!(metadata::read(&updated).unwrap(), data);
    assert_eq!(metadata::write(&updated, &data).unwrap(), updated);
    assert_eq!(data.properties["Mass"]["value"]["future"], true);
    assert_eq!(data.properties["Mass"]["provenance"], "test");
    assert_eq!(
        data.properties["Future"]["value"]["preserve"],
        json!(u64::MAX)
    );
    assert!(!markdown::render(&updated)
        .html
        .contains("loreforge-metadata"));
    assert!(!markdown::render(&updated).targets.contains("not a link"));
    let dir = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(dir.path()).unwrap();
    w.save(article("story", &updated), None).unwrap();
    w.save(article("story", "# Story\nReplaced prose"), Some(updated))
        .unwrap();
    assert_eq!(
        metadata::read(&w.article("story").unwrap().body).unwrap(),
        data
    );
}

#[test]
fn typed_properties_filters_templates_and_reference_backlinks() {
    let _guard = TEST_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(dir.path()).unwrap();
    for (id, n) in [
        ("a", 9007199254740993_u64),
        ("b", 9007199254740992),
        ("c", 42),
    ] {
        let mut d = ArticleMetadata::default();
        metadata::set_property(
            &mut d,
            "Population".into(),
            json!({"type":"number","value":n}),
        )
        .unwrap();
        metadata::set_property(
            &mut d,
            "Friend".into(),
            json!({"type":"article","value":"slug:target"}),
        )
        .unwrap();
        metadata::set_property(&mut d,"Founded".into(),json!({"type":"date","value":{"kind":"moment","moment":{"axis":"world","tick":"-12345678901234567890"}}})).unwrap();
        metadata::set_property(
            &mut d,
            "Area".into(),
            json!({"type":"quantity","value":{"amount":10,"unit":"km²"}}),
        )
        .unwrap();
        metadata::set_property(&mut d,"Locations".into(),json!({"type":"list","value":[{"type":"atlas","value":{"kind":"feature","map":"a".repeat(32),"era":"present","feature":"id-1"}}]})).unwrap();
        d.canon = Some("tentative".into());
        d.apply_template(&metadata::Registry::default().templates["Country"]);
        assert_eq!(d.properties["Population"]["value"], json!(n));
        w.save(
            article(id, &metadata::write("# Article", &d).unwrap()),
            None,
        )
        .unwrap();
    }
    w.save(article("target", "# Target"), None).unwrap();
    assert_eq!(w.backlinks("target").unwrap(), ["a", "b", "c"]);
    let index = w.metadata_index().unwrap();
    let query = Filter {
        canon: "tentative".into(),
        property: "Population".into(),
        operator: "gt".into(),
        value: "9007199254740992.0".into(),
        sort: "Population".into(),
        ..Default::default()
    };
    assert_eq!(
        metadata::filtered(&w.search("").unwrap(), &index, &query),
        ["a"]
    );
    let query = Filter {
        sort: "Population".into(),
        ..Default::default()
    };
    assert_eq!(
        metadata::filtered(&w.search("").unwrap(), &index, &query),
        ["c", "b", "a", "target"]
    );
    assert!(metadata::property_from_input("boolean", "42").is_err());
    assert!(metadata::property_from_input(
        "date",
        r#"{"kind":"moment","moment":{"axis":"world","tick":"01"}}"#
    )
    .is_err());
    assert!(metadata::property_from_input("quantity", r#"{"amount":3,"unit":""}"#).is_err());
}

#[test]
fn invalid_versions_and_bulk_preflight_do_not_overwrite() {
    let _guard = TEST_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(dir.path()).unwrap();
    w.save(article("a", "old"), None).unwrap();
    let root = std::path::PathBuf::from(w.info().path);
    w.edit_metadata_registry(None, new_tag("x")).unwrap();
    let expected = w.metadata_index().unwrap().expected;
    fs::write(
        root.join("articles/b.md"),
        "<!-- loreforge-metadata\n{\"version\":999}\n-->\n# Future",
    )
    .unwrap();
    assert!(w
        .bulk_tags(vec!["a".into(), "b".into()], "x", true, expected.clone())
        .is_err());
    assert_eq!(w.article("a").unwrap().body, "old");
    fs::write(root.join(FILE), r#"{"version":999}"#).unwrap();
    assert!(w.edit_metadata_registry(expected, new_tag("y")).is_err());
    assert_eq!(
        fs::read_to_string(root.join(FILE)).unwrap(),
        r#"{"version":999}"#
    );
    w.refresh().unwrap();
    assert!(w.metadata_index().unwrap().issue.is_some());
}

#[test]
fn registry_only_git_commit_and_unknown_registry_fields() {
    let _guard = TEST_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(temp.path()).unwrap();
    let root = std::path::PathBuf::from(w.info().path);
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    git(&["init", "-b", "main"]);
    git(&["config", "user.name", "Test"]);
    git(&["config", "user.email", "test@example.com"]);
    git(&["commit", "--allow-empty", "-m", "init"]);
    let original = r#"{"version":1,"future":{"sentinel":true},"tags":{},"templates":{}}"#;
    fs::write(root.join(FILE), original).unwrap();
    w.edit_metadata_registry(Some(original.into()), new_tag("tag"))
        .unwrap();
    fs::write(root.join("unrelated.txt"), "not tracked").unwrap();
    w.commit_articles("metadata only").unwrap();
    assert_eq!(
        git(&["show", "--pretty=format:", "--name-only", "HEAD"]).trim(),
        FILE
    );
    assert_eq!(
        w.metadata_index().unwrap().registry.extra["future"]["sentinel"],
        true
    );
    assert!(git(&["status", "--porcelain"]).contains("?? unrelated.txt"));
}

#[test]
fn custom_calendar_dates_use_actual_ticks_and_incomparable_axes() {
    let _guard = TEST_LOCK.lock().unwrap();
    let calendar:loreforge_core::chronology::Calendar=serde_json::from_value(json!({
        "id":"moon","name":"Moon","axis":"world","year_zero":true,"rules":[{
            "id":"old","anchor":"0","anchor_year":0,"anchor_day":1,"ticks_per_day":60,
            "patterns":[[{"name":"Tides","kind":"month","days":90,"advances_week":true}]],"cycle":[0]
        }]
    })).unwrap();
    let date = json!({"type":"date","value":{"kind":"civil","calendar":"moon","date":{"rule":"old","year":0,"day":2,"time":0}}});
    let moment =
        json!({"type":"date","value":{"kind":"moment","moment":{"axis":"world","tick":"60"}}});
    let other =
        json!({"type":"date","value":{"kind":"moment","moment":{"axis":"foreign","tick":"60"}}});
    metadata::validate_property(&date, 0).unwrap();
    assert_eq!(
        metadata::compare(&date, &moment, std::slice::from_ref(&calendar)),
        Some(std::cmp::Ordering::Equal)
    );
    assert_eq!(
        metadata::compare(&date, &other, std::slice::from_ref(&calendar)),
        None
    );
    assert_eq!(metadata::compare(&date, &moment, &[]), None);
    assert!(metadata::validate_property(&json!({"type":"calendar","value":"moon"}), 0).is_ok());
    let invalid = json!({"type":"date","value":{"kind":"civil","calendar":"moon","date":{"rule":"old","year":0,"day":91,"time":0}}});
    assert!(metadata::date_moment(&invalid["value"], &[calendar]).is_none());
}

#[test]
fn malformed_or_lossy_metadata_cannot_be_silently_rewritten() {
    let _guard = TEST_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _) = Workspaces::open(dir.path()).unwrap();
    app.save(article("story", "hello"), None).unwrap();
    let path = dir.path().join("world/articles/story.md");
    let bad = "<!-- loreforge-metadata\n{\"private\":1}";
    fs::write(&path, bad).unwrap();
    assert!(app
        .save(article("story", "new prose"), Some(bad.into()))
        .is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), bad);
    for json in [
        r#"{"x":[{"key":1,"\u006bey":2}]}"#,
        r#"{"hidden":18446744073709551616}"#,
        r#"{"hidden":-9223372036854775809}"#,
    ] {
        let raw = format!("<!-- loreforge-metadata\n{json}\n-->\nProse");
        assert!(metadata::write(&raw, &ArticleMetadata::default()).is_err());
        assert!(metadata::Registry::parse(json).is_err());
    }
    for n in [i64::MIN.to_string(), u64::MAX.to_string(), "0".into()] {
        let raw=format!("\u{feff}<!-- loreforge-metadata\r\n{{\"x\":{n},\"text\":\"18446744073709551616\"}}\r\n-->\r\n# ⚓\r\n");
        let data = metadata::read(&raw).unwrap();
        assert_eq!(data.extra["x"].to_string(), n);
        let saved = metadata::write(&raw, &data).unwrap();
        assert!(saved.starts_with('\u{feff}'));
        assert_eq!(saved.matches("loreforge-metadata").count(), 1);
        assert_eq!(metadata::split(&saved).unwrap().1, "# ⚓\r\n");
        assert_eq!(metadata::read(&saved).unwrap(), data);
    }
    let mut deep = json!({"type":"boolean","value":true});
    for _ in 0..33 {
        deep = json!({"type":"list","value":[deep]});
    }
    assert!(metadata::validate_property(&deep, 0).is_err());
}

#[test]
fn preflight_skips_no_readonly_failure_or_recursive_move() {
    let _guard = TEST_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(dir.path()).unwrap();
    w.edit_metadata_registry(None, new_tag("ports")).unwrap();
    let expected = w.metadata_index().unwrap().expected;
    assert!(w
        .edit_metadata_registry(
            expected.clone(),
            RegistryEdit::Rename {
                id: "ports".into(),
                path: "ports/east".into()
            }
        )
        .is_err());
    for slug in ["a", "z"] {
        w.save(article(slug, "prose"), None).unwrap();
    }
    let z = dir.path().join("world/articles/z.md");
    let original = fs::metadata(&z).unwrap().permissions();
    let mut permissions = original.clone();
    permissions.set_readonly(true);
    fs::set_permissions(&z, permissions).unwrap();
    let result = w.bulk_tags(vec!["a".into(), "z".into()], "ports", true, expected);
    fs::set_permissions(z, original).unwrap();
    assert!(result.unwrap_err().contains("read-only"));
    assert_eq!(w.article("a").unwrap().body, "prose");
}
