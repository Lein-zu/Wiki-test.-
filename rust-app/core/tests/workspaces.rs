use std::fs;

use loreforge_core::{workspace::Workspaces, Article};

fn article(id: &str, body: &str) -> Article {
    Article {
        id: id.into(),
        body: body.into(),
    }
}

#[test]
fn markdown_is_authoritative_and_rebuilds_the_index() {
    let sandbox = tempfile::tempdir().unwrap();
    let data = sandbox.path().join("app");
    let (mut world, notice) = Workspaces::open(&data).unwrap();
    assert!(notice.is_none());
    assert!(world.info().is_default);
    assert!(Workspaces::open(&data).is_err());

    let vafige = article("vafige", "A capital at [[uon]], with café and Καφές.");
    let mut result = world.save(vafige.clone(), None).unwrap();
    assert!(result.index_warning.take().is_none());
    assert_eq!(world.search("CAFÉ").unwrap(), ["vafige"]);
    assert_eq!(world.search("ΚΑΦΈΣ").unwrap(), ["vafige"]);
    assert!(world.search("\" OR *").unwrap().is_empty());
    assert_eq!(world.backlinks("uon").unwrap(), ["vafige"]);
    assert!(world.save(article("../escape", "outside"), None).is_err());
    assert!(world.save(article("aux", "reserved"), None).is_err());
    assert!(world.save(vafige.clone(), None).is_err());

    let file = data.join("world/articles/vafige.md");
    fs::write(&file, "External edit [[bans]]").unwrap();
    assert!(world
        .save(article("vafige", "stale edit"), Some(vafige.body))
        .is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), "External edit [[bans]]");
    world.refresh().unwrap();
    assert!(world.backlinks("uon").unwrap().is_empty());
    assert_eq!(world.backlinks("bans").unwrap(), ["vafige"]);
    drop(world);

    let (mut reopened, _) = Workspaces::open(&data).unwrap();
    assert_eq!(reopened.search("external").unwrap(), ["vafige"]);
    assert_eq!(
        reopened.article("vafige").unwrap().body,
        "External edit [[bans]]"
    );
    assert!(!data.join("index.sqlite").exists());
}

#[test]
fn workspace_switch_is_isolated_and_remembered_with_a_default_fallback() {
    let sandbox = tempfile::tempdir().unwrap();
    let data = sandbox.path().join("app");
    let other = sandbox.path().join("second world");
    fs::create_dir(&other).unwrap();
    let (mut world, _) = Workspaces::open(&data).unwrap();
    world.save(article("home", "default text"), None).unwrap();
    assert!(!world.select(Some(&other)).unwrap().is_default);
    assert!(world.search("").unwrap().is_empty());
    world.save(article("home", "second text"), None).unwrap();
    assert!(world.select(Some(&other.join("missing"))).is_err());
    assert_eq!(world.article("home").unwrap().body, "second text");
    drop(world);

    let (world, _) = Workspaces::open(&data).unwrap();
    assert_eq!(world.article("home").unwrap().body, "second text");
    drop(world);

    fs::rename(&other, sandbox.path().join("moved")).unwrap();
    let (world, notice) = Workspaces::open(&data).unwrap();
    assert!(notice.unwrap().contains("saved selection failed"));
    assert!(world.info().is_default);
    assert_eq!(world.article("home").unwrap().body, "default text");
}

#[cfg(unix)]
#[test]
fn rejects_symlinked_articles_and_article_directories() {
    use std::os::unix::fs::symlink;

    let sandbox = tempfile::tempdir().unwrap();
    let data = sandbox.path().join("app");
    let outside = sandbox.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("test.md"), "outside").unwrap();
    let (mut world, _) = Workspaces::open(&data).unwrap();
    let path = data.join("world/articles");
    symlink(&outside, &path).unwrap();
    assert!(world.article("test").is_err());
    assert!(world
        .save(article("test", "overwrite"), Some("outside".into()))
        .is_err());
    fs::remove_file(&path).unwrap();

    fs::create_dir(&path).unwrap();
    symlink(outside.join("test.md"), path.join("test.md")).unwrap();
    assert!(world.refresh().is_err());
    assert!(world
        .save(article("test", "overwrite"), Some("outside".into()))
        .is_err());
    assert_eq!(
        fs::read_to_string(outside.join("test.md")).unwrap(),
        "outside"
    );
}
