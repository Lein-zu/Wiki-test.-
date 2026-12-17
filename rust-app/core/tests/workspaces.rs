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

#[test]
fn conflict_invalidates_stale_index_and_never_resurrects_a_deletion() {
    let data = tempfile::tempdir().unwrap();
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    let file = data.path().join("world/articles/a.md");
    world.save(article("a", "first [[old]]"), None).unwrap();
    fs::write(&file, "second [[new]]").unwrap();
    assert!(world
        .save(article("a", "late"), Some("first [[old]]".into()))
        .is_err());
    assert_eq!(world.search("second").unwrap(), ["a"]);
    assert!(world.backlinks("old").unwrap().is_empty());
    assert_eq!(world.backlinks("new").unwrap(), ["a"]);
    fs::remove_file(&file).unwrap();
    assert!(world
        .save(article("a", "late"), Some("second [[new]]".into()))
        .is_err());
    assert!(!file.exists());
    assert!(world.search("").unwrap().is_empty());
}

#[test]
fn failed_index_rebuild_preserves_markdown_and_recovers_without_duplicates() {
    let data = tempfile::tempdir().unwrap();
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    world.save(article("a", "first [[old]]"), None).unwrap();
    let dir = data.path().join("world/articles");
    fs::write(dir.join("bad.md"), [0xff]).unwrap();
    assert!(world.refresh().is_err());
    assert!(world.search("first").is_err());
    let result = world
        .save(article("a", "second [[new]]"), Some("first [[old]]".into()))
        .unwrap();
    assert!(result.index_warning.is_some());
    assert_eq!(world.article("a").unwrap().body, "second [[new]]");
    assert_eq!(fs::read(dir.join("bad.md")).unwrap(), [0xff]);
    fs::remove_file(dir.join("bad.md")).unwrap();
    for i in 0..5 {
        let current = world.article("a").unwrap();
        world
            .save(
                article("a", &format!("version {i} [[new]]")),
                Some(current.body),
            )
            .unwrap();
        assert_eq!(world.search("").unwrap(), ["a"]);
        assert_eq!(world.backlinks("new").unwrap(), ["a"]);
        assert!(world.backlinks("old").unwrap().is_empty());
    }
}

#[cfg(unix)]
#[test]
fn refuses_swapped_roots_and_linked_saved_selections() {
    use std::os::unix::fs::symlink;
    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path().join("selected");
    let moved = sandbox.path().join("original");
    let data = sandbox.path().join("data");
    fs::create_dir(&root).unwrap();
    let (mut world, _) = Workspaces::open(&data).unwrap();
    world.select(Some(&root)).unwrap();
    fs::rename(&root, &moved).unwrap();
    fs::create_dir(&root).unwrap();
    assert!(world.save(article("a", "wrong folder"), None).is_err());
    assert!(!root.join("articles").exists());
    assert!(world.search("").is_err());
    drop(world);
    fs::remove_dir(&root).unwrap();
    symlink(moved, root).unwrap();
    let (world, warning) = Workspaces::open(&data).unwrap();
    assert!(world.info().is_default);
    assert!(warning.is_some());
}

#[cfg(unix)]
#[test]
fn concurrent_writers_and_hardlinks_fail_closed() {
    let data = tempfile::tempdir().unwrap();
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    let root = data.path().join("world");
    let lock = fs::File::open(&root).unwrap();
    lock.try_lock().unwrap();
    assert!(world.save(article("a", "locked"), None).is_err());
    drop(lock);
    world.save(article("a", "original"), None).unwrap();
    let outside = data.path().join("private");
    fs::hard_link(root.join("articles/a.md"), &outside).unwrap();
    assert!(world.article("a").is_err());
    assert!(world
        .save(article("a", "overwrite"), Some("original".into()))
        .is_err());
    assert_eq!(fs::read_to_string(outside).unwrap(), "original");
}

#[test]
fn malformed_default_article_cannot_prevent_switching_workspaces() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().join("world/articles");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("broken.md"), [0xff]).unwrap();
    fs::write(dir.join("valid.md"), "still readable").unwrap();
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    assert!(world.search("").is_err());
    assert_eq!(world.article("valid").unwrap().body, "still readable");
    let other = tempfile::tempdir().unwrap();
    world.select(Some(other.path())).unwrap();
    assert!(world.search("").unwrap().is_empty());
    assert_eq!(fs::read(dir.join("broken.md")).unwrap(), [0xff]);
}

#[test]
fn a_read_only_article_cannot_be_replaced_through_its_parent() {
    let data = tempfile::tempdir().unwrap();
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    world.save(article("protected", "original"), None).unwrap();
    let path = data.path().join("world/articles/protected.md");
    let original = fs::metadata(&path).unwrap().permissions();
    let mut locked = original.clone();
    locked.set_readonly(true);
    fs::set_permissions(&path, locked).unwrap();
    assert!(world
        .save(article("protected", "changed"), Some("original".into()))
        .is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "original");
    fs::set_permissions(&path, original).unwrap();
}

#[test]
fn disk_databases_and_sidecars_are_never_opened_as_the_index() {
    let data = tempfile::tempdir().unwrap();
    let root = data.path().join("world");
    fs::create_dir(&root).unwrap();
    let files = [
        data.path().join("index.sqlite"),
        data.path().join("index.sqlite-wal"),
        root.join("index.sqlite"),
        root.join("index.sqlite-wal"),
    ];
    for file in &files {
        fs::write(file, "unrelated data").unwrap();
    }
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    world.save(article("a", "authoritative"), None).unwrap();
    world.refresh().unwrap();
    assert_eq!(world.search("authoritative").unwrap(), ["a"]);
    drop(world);
    for file in files {
        assert_eq!(fs::read_to_string(file).unwrap(), "unrelated data");
    }
}
