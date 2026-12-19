use std::{fs, path::Path, process::Command};

use super::*;

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "-c",
            "user.email=loreforge-test@example.invalid",
            "-c",
            "user.name=Loreforge Test",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
}

fn edit(root: &Path, content: &str) {
    fs::create_dir_all(root.join("articles")).unwrap();
    fs::write(root.join("articles/vafige.md"), content).unwrap();
}

fn commit(root: &Path, title: &str) {
    git(root, &["add", "--", "articles"]);
    git(root, &["commit", "-m", title]);
}

#[test]
fn validates_remote_identity_without_exposing_credentials() {
    assert_eq!(
        github_repository("git@github.com:Writer/Canon.git").unwrap(),
        "Writer/Canon"
    );
    assert_eq!(
        github_repository("https://github.com/Writer/Canon").unwrap(),
        "Writer/Canon"
    );
    for invalid in [
        "https://github.com/Lein-zu/WIKI-TEST.-.git",
        "https://secret@github.com/Writer/Canon",
        "https://github.com/Writer/Canon.git\nhttps://github.com/Writer/Other",
        "https://github.com.evil.invalid/Writer/Canon",
        "file:///etc",
        "ext::fake",
        "https://github.com/Writer/../Canon",
    ] {
        let error = github_repository(invalid).unwrap_err();
        assert!(!error.contains("secret"));
    }
}

#[test]
fn sync_handles_fast_forward_dirty_tree_divergence_and_history() {
    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path();
    git(
        root,
        &["init", "--bare", "--initial-branch=main", "remote.git"],
    );
    git(root, &["init", "--initial-branch=main", "writer"]);
    let author = root.join("writer");
    edit(&author, "# Draft one");
    commit(&author, "First revision");
    let first = git(&author, &["rev-parse", "HEAD"]);
    git(&author, &["remote", "add", "origin", "../remote.git"]);
    git(&author, &["push", "origin", "main"]);
    git(root, &["clone", "remote.git", "editor"]);
    let editor = root.join("editor").canonicalize().unwrap();
    let mut app = Git::open(&editor).unwrap();
    app.local_remote = true;
    let target = app.target().unwrap();

    assert!(app
        .sync(Direction::Pull, &target)
        .unwrap()
        .contains("already"));
    edit(&author, "# ChatGPT edit");
    commit(&author, "Remote update");
    git(&author, &["push", "origin", "main"]);

    fs::write(editor.join("untracked.md"), "uncommitted").unwrap();
    assert!(app
        .sync(Direction::Pull, &target)
        .unwrap_err()
        .contains("clean"));
    fs::remove_file(editor.join("untracked.md")).unwrap();
    assert!(app
        .sync(Direction::Push, &target)
        .unwrap_err()
        .contains("ahead"));
    assert!(app
        .sync(Direction::Pull, &target)
        .unwrap()
        .contains("fast-forward"));
    assert_eq!(
        fs::read_to_string(editor.join("articles/vafige.md")).unwrap(),
        "# ChatGPT edit"
    );
    let history = app.history("vafige").unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].subject, "Remote update");
    assert!(history[0].contains_article);
    assert_eq!(app.revision("vafige", &first).unwrap().body, "# Draft one");

    git(&editor, &["config", "user.name", "Loreforge Test"]);
    git(
        &editor,
        &["config", "user.email", "loreforge-test@example.invalid"],
    );
    git(&editor, &["config", "commit.gpgsign", "false"]);
    edit(&editor, "# Desktop edit");
    fs::write(editor.join("unrelated.md"), "excluded").unwrap();
    git(&editor, &["add", "unrelated.md"]);
    assert!(app
        .commit_articles("Desktop update")
        .unwrap_err()
        .contains("outside"));
    git(&editor, &["restore", "--staged", "unrelated.md"]);
    fs::remove_file(editor.join("unrelated.md")).unwrap();
    app.commit_articles("Desktop update").unwrap();
    assert!(app
        .sync(Direction::Push, &target)
        .unwrap()
        .contains("Pushed"));
    git(&author, &["pull", "--ff-only", "origin", "main"]);
    assert_eq!(
        fs::read_to_string(author.join("articles/vafige.md")).unwrap(),
        "# Desktop edit"
    );

    edit(&editor, "# Local new draft");
    app.commit_articles("Local branch change").unwrap();
    fs::remove_file(author.join("articles/vafige.md")).unwrap();
    commit(&author, "Deleted remotely");
    git(&author, &["push", "origin", "main"]);
    for direction in [Direction::Pull, Direction::Push] {
        assert!(app
            .sync(direction, &target)
            .unwrap_err()
            .contains("diverged"));
    }
    assert_eq!(
        fs::read_to_string(editor.join("articles/vafige.md")).unwrap(),
        "# Local new draft"
    );
    let author_app = Git::open(&author.canonicalize().unwrap()).unwrap();
    assert!(!author_app.history("vafige").unwrap()[0].contains_article);
}

#[test]
fn refuses_mismatched_push_and_fetch_destinations() {
    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path().canonicalize().unwrap();
    git(&root, &["init", "--initial-branch=main"]);
    git(
        &root,
        &["remote", "add", "origin", "https://github.com/Writer/Canon"],
    );
    git(
        &root,
        &[
            "remote",
            "set-url",
            "--push",
            "origin",
            "git@github.com:Writer/Other.git",
        ],
    );
    assert!(Git::open(&root)
        .unwrap()
        .target()
        .unwrap_err()
        .contains("same GitHub repository"));
}

fn repository() -> (tempfile::TempDir, Git) {
    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path().canonicalize().unwrap();
    git(&root, &["init", "--initial-branch=main"]);
    git(&root, &["config", "user.name", "Loreforge Test"]);
    git(&root, &["config", "user.email", "test@example.invalid"]);
    git(&root, &["config", "commit.gpgsign", "false"]);
    git(&root, &["config", "core.autocrlf", "false"]);
    edit(&root, "original");
    commit(&root, "base");
    (sandbox, Git::open(&root).unwrap())
}

#[test]
fn preserves_staged_content_even_when_disk_matches_head() {
    let (_dir, app) = repository();
    let root = &app.root;
    let head = app.head().unwrap();
    edit(root, "only in index");
    git(root, &["add", "articles"]);
    for text in ["original", "third version"] {
        edit(root, text);
        assert!(app
            .commit_articles("unsafe")
            .unwrap_err()
            .contains("staged"));
        assert_eq!(app.head().unwrap(), head);
        assert_eq!(git(root, &["show", ":articles/vafige.md"]), "only in index");
        assert_eq!(
            fs::read_to_string(root.join("articles/vafige.md")).unwrap(),
            text
        );
    }
}

#[test]
fn handles_new_and_deleted_articles_without_committing_unrelated_files() {
    let (_dir, app) = repository();
    let root = &app.root;
    fs::write(root.join("world.toml"), "private").unwrap();
    fs::write(root.join("articles/second.md"), "second").unwrap();
    app.commit_articles("addition").unwrap();
    assert_eq!(git(root, &["show", "HEAD:articles/second.md"]), "second");
    fs::remove_file(root.join("articles/second.md")).unwrap();
    app.commit_articles("deletion").unwrap();
    assert_eq!(
        git(root, &["ls-tree", "-r", "--name-only", "HEAD"]),
        "articles/vafige.md"
    );
    assert_eq!(git(root, &["status", "--porcelain"]), "?? world.toml");
}

#[test]
fn hidden_edits_ignored_articles_and_in_progress_operations_block_sync() {
    let (_dir, app) = repository();
    let root = &app.root;
    for flag in ["assume-unchanged", "skip-worktree"] {
        git(
            root,
            &["update-index", &format!("--{flag}"), "articles/vafige.md"],
        );
        assert!(app.ensure_clean().unwrap_err().contains("hidden"));
        assert!(app.commit_articles("test").is_err());
        git(
            root,
            &[
                "update-index",
                &format!("--no-{flag}"),
                "articles/vafige.md",
            ],
        );
    }
    fs::write(root.join(".git/info/exclude"), "articles/secret.md\n").unwrap();
    fs::write(root.join("articles/secret.md"), "ignored").unwrap();
    assert!(app.ensure_clean().unwrap_err().contains("ignores"));
    fs::remove_file(root.join("articles/secret.md")).unwrap();
    fs::write(root.join(".git/MERGE_HEAD"), app.head().unwrap()).unwrap();
    assert!(app.ensure_clean().unwrap_err().contains("in-progress"));
}

#[test]
fn rejects_bad_remote_articles_before_checkout_and_preserves_fetch_head() {
    let (dir, _author) = repository();
    let root = dir.path();
    let clone = tempfile::tempdir().unwrap();
    git(root, &["clone", ".", clone.path().to_str().unwrap()]);
    let mut app = Git::open(&clone.path().canonicalize().unwrap()).unwrap();
    app.local_remote = true;
    let target = app.target().unwrap();
    let head = app.head().unwrap();
    let fetch_head = app.root.join(".git/FETCH_HEAD");
    fs::write(&fetch_head, "owned by another client").unwrap();

    for (name, body) in [("vafige.md", &[0xff][..]), ("UPPER.md", b"text")] {
        fs::write(root.join("articles").join(name), body).unwrap();
        commit(root, "bad article");
        assert!(app
            .sync(Direction::Pull, &target)
            .unwrap_err()
            .contains("article"));
        assert_eq!(app.head().unwrap(), head);
        assert_eq!(
            fs::read_to_string(&fetch_head).unwrap(),
            "owned by another client"
        );
        assert_eq!(
            fs::read_to_string(app.root.join("articles/vafige.md")).unwrap(),
            "original"
        );
    }
}

#[test]
fn git_diagnostics_do_not_echo_config_or_helper_output() {
    let (_dir, app) = repository();
    let output = app.output(["invalid-secret-value"]).unwrap();
    assert!(!output.status.success());
    assert!(!git_error("command", &output).contains("secret"));
    assert!(github_repository("git@github.com:Lein-zu/Wiki-test.-.GIT").is_err());
}

#[test]
fn a_missing_directory_does_not_become_a_mass_deletion_commit() {
    let (_dir, app) = repository();
    let before = app.head().unwrap();
    fs::rename(app.root.join("articles"), app.root.join("moved")).unwrap();
    assert!(app.commit_articles("test").unwrap_err().contains("missing"));
    assert_eq!(app.head().unwrap(), before);
    assert_eq!(git(&app.root, &["show", ":articles/vafige.md"]), "original");
}

#[cfg(unix)]
#[test]
fn incoming_symlink_is_rejected_before_merge() {
    let (_dir, app) = repository();
    let first = app.head().unwrap();
    let path = app.root.join("articles/vafige.md");
    fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink("../outside", path).unwrap();
    commit(&app.root, "symlink");
    assert!(app.validate_incoming(&first, &app.head().unwrap()).is_err());
}

#[test]
fn atlas_sync_validates_tiles_and_keeps_scoped_commits_safe() {
    use crate::workspace::Workspaces;

    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path();
    git(
        root,
        &["init", "--bare", "--initial-branch=main", "remote.git"],
    );
    git(root, &["init", "--initial-branch=main", "author"]);
    let author = root.join("author");
    edit(&author, "First");
    commit(&author, "First");
    git(&author, &["remote", "add", "origin", "../remote.git"]);
    git(&author, &["push", "origin", "main"]);
    git(root, &["clone", "remote.git", "editor"]);
    let editor = root.join("editor").canonicalize().unwrap();
    let mut sync = Git::open(&editor).unwrap();
    sync.local_remote = true;
    let target = sync.target().unwrap();

    git(&author, &["config", "user.name", "Loreforge Test"]);
    git(
        &author,
        &["config", "user.email", "loreforge-test@example.invalid"],
    );
    git(&author, &["config", "commit.gpgsign", "false"]);
    let source = root.join("source.png");
    let image = fs::File::create(&source).unwrap();
    let mut encoder = png::Encoder::new(image, 3, 3);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[252; 36]).unwrap();
    writer.finish().unwrap();
    let (mut service, _) = Workspaces::open(&root.join("app")).unwrap();
    service.select(Some(&author)).unwrap();
    let map = service.atlas_import(&source, "Synthetic".into()).unwrap();
    let vector = service
        .vector(crate::atlas::vector::Request::Practice)
        .unwrap();
    use crate::atlas::vector::{Command as EditVector, Request};
    let preview = service
        .plan_vector(Request::Plan {
            map: vector.map.clone(),
            era: "present".into(),
            expected: vector.token,
            command: Box::new(EditVector::MoveVertex {
                id: "b".into(),
                point: [54., 1.],
            }),
        })
        .unwrap();
    let edited = service
        .plan_vector(Request::Apply {
            receipt: preview.token,
        })
        .unwrap();
    assert!(service.commit_atlas("Do not publish recovery").is_err());
    service
        .plan_vector(Request::History {
            map: vector.map.clone(),
            expected: edited.token,
            action_kind: "save".into(),
        })
        .unwrap();
    edit(&author, "Uncommitted article");
    git(&author, &["add", "articles/vafige.md"]);
    assert!(service
        .commit_atlas("Refuse staging")
        .unwrap_err()
        .contains("staged"));
    assert_eq!(
        git(&author, &["show", ":articles/vafige.md"]),
        "Uncommitted article"
    );
    git(&author, &["restore", "--staged", "articles/vafige.md"]);
    service.commit_atlas("Imported map and raster").unwrap();
    assert_eq!(
        git(&author, &["status", "--short"]),
        " M articles/vafige.md"
    );
    git(&author, &["push", "origin", "main"]);
    assert!(sync
        .sync(Direction::Pull, &target)
        .unwrap()
        .contains("fast-forward"));
    let vector_path = editor.join(format!("atlas/maps/{}.json", vector.map));
    let roundtrip = crate::atlas::vector::MapV2::parse(&fs::read(vector_path).unwrap()).unwrap();
    assert_eq!(roundtrip.id, vector.map);
    assert_eq!(roundtrip.eras[0].items.len(), 3);
    assert_eq!(roundtrip.eras[0].vertices["b"], [54., 1.]);
    let tile = format!("atlas/assets/{}/0/0-0.png", map.map.asset);
    let bytes = fs::read(editor.join(&tile)).unwrap();
    let head = git(&editor, &["rev-parse", "HEAD"]);
    fs::write(author.join(&tile), [0; 60]).unwrap();
    git(&author, &["add", "--", &tile]);
    git(&author, &["commit", "-m", "Bad PNG"]);
    git(&author, &["push", "origin", "main"]);
    assert!(sync
        .sync(Direction::Pull, &target)
        .unwrap_err()
        .contains("Invalid atlas tile"));
    assert_eq!(fs::read(editor.join(&tile)).unwrap(), bytes);
    assert_eq!(git(&editor, &["rev-parse", "HEAD"]), head);
    fs::remove_file(author.join(&tile)).unwrap();
    git(&author, &["add", "--", &tile]);
    git(&author, &["commit", "-m", "Missing tile"]);
    git(&author, &["push", "origin", "main"]);
    assert!(sync
        .sync(Direction::Pull, &target)
        .unwrap_err()
        .contains("missing or extra tiles"));
    assert_eq!(git(&editor, &["rev-parse", "HEAD"]), head);
    fs::write(editor.join(".git/info/exclude"), "atlas/ignored.json\n").unwrap();
    fs::write(editor.join("atlas/ignored.json"), "ignored").unwrap();
    assert!(sync
        .sync(Direction::Pull, &target)
        .unwrap_err()
        .contains("ignores atlas"));
}

#[test]
fn chronology_sync_checks_schema_and_refuses_divergent_histories() {
    use crate::chronology::storage::FILE;

    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path();
    git(
        root,
        &["init", "--bare", "--initial-branch=main", "remote.git"],
    );
    git(root, &["init", "--initial-branch=main", "writer"]);
    let author = root.join("writer");
    edit(&author, "zero");
    commit(&author, "Base");
    git(&author, &["remote", "add", "origin", "../remote.git"]);
    git(&author, &["push", "origin", "main"]);
    git(root, &["clone", "remote.git", "reader"]);
    let local = root.join("reader").canonicalize().unwrap();
    let mut app = Git::open(&local).unwrap();
    app.local_remote = true;
    let target = app.target().unwrap();
    let before = git(&local, &["rev-parse", "HEAD"]);
    fs::write(author.join(FILE), r#"{"version":999}"#).unwrap();
    git(&author, &["add", FILE]);
    git(&author, &["commit", "-m", "Unsupported chronology"]);
    git(&author, &["push", "origin", "main"]);
    assert!(app
        .sync(Direction::Pull, &target)
        .unwrap_err()
        .contains("chronology validation"));
    assert_eq!(git(&local, &["rev-parse", "HEAD"]), before);
    assert!(!local.join(FILE).exists());

    fs::write(author.join(FILE), r#"{"version":1}"#).unwrap();
    git(&author, &["add", FILE]);
    git(&author, &["commit", "-m", "Valid chronology"]);
    git(&author, &["push", "origin", "main"]);
    assert!(app.sync(Direction::Pull, &target).is_ok());
    let valid = git(&local, &["rev-parse", "HEAD"]);
    git(&author, &["rm", FILE]);
    git(&author, &["commit", "-m", "Remove chronology"]);
    git(&author, &["push", "origin", "main"]);
    assert!(app
        .sync(Direction::Pull, &target)
        .unwrap_err()
        .contains("delete the chronology"));
    assert_eq!(git(&local, &["rev-parse", "HEAD"]), valid);
    assert!(local.join(FILE).is_file());
    git(&author, &["revert", "--no-edit", "HEAD"]);
    git(&author, &["push", "origin", "main"]);
    app.sync(Direction::Pull, &target).unwrap();
    git(&local, &["config", "user.name", "Loreforge Test"]);
    git(&local, &["config", "user.email", "test@example.invalid"]);
    git(&local, &["config", "commit.gpgsign", "false"]);
    fs::write(local.join(FILE), "{\"version\":1,\"events\":[]}").unwrap();
    fs::write(local.join("unrelated.txt"), "separate work").unwrap();
    git(&local, &["add", "unrelated.txt"]);
    assert!(app
        .commit_chronology("Local history")
        .unwrap_err()
        .contains("staged"));
    git(&local, &["restore", "--staged", "unrelated.txt"]);
    fs::remove_file(local.join("unrelated.txt")).unwrap();
    app.commit_chronology("Local history").unwrap();
    fs::write(author.join(FILE), "{\"version\":1,\"calendars\":[]}").unwrap();
    git(&author, &["add", FILE]);
    git(&author, &["commit", "-m", "Remote history"]);
    git(&author, &["push", "origin", "main"]);
    assert!(app
        .sync(Direction::Push, &target)
        .unwrap_err()
        .contains("diverged"));
    assert!(app
        .sync(Direction::Pull, &target)
        .unwrap_err()
        .contains("diverged"));
    assert_eq!(
        fs::read_to_string(local.join(FILE)).unwrap(),
        "{\"version\":1,\"events\":[]}"
    );
}

#[test]
fn prospective_sync_tree_must_preserve_articles_and_readable_metadata() {
    let (_dir, app) = repository();
    let first = app.head().unwrap();
    edit(&app.root, "<!-- loreforge-metadata\n{\"x\":1,\"x\":2}\n-->");
    commit(&app.root, "ambiguous metadata");
    assert!(app
        .validate_incoming(&first, &app.head().unwrap())
        .unwrap_err()
        .contains("metadata"));
    git(&app.root, &["rm", "articles/vafige.md"]);
    git(
        &app.root,
        &["commit", "-m", "accidentally removed the last article"],
    );
    assert!(app
        .validate_incoming(&first, &app.head().unwrap())
        .unwrap_err()
        .contains("all Markdown"));
}

#[test]
fn sync_distinguishes_moves_from_copied_or_lost_ids() {
    let (_dir, app) = repository();
    let original = app.head().unwrap();
    let bound = crate::atlas::attach_article_id("Capital", &"a".repeat(32));
    edit(&app.root, &bound);
    commit(&app.root, "bind capital");
    let first = app.head().unwrap();
    app.validate_incoming(&original, &first).unwrap();
    fs::write(app.root.join("articles/other.md"), &bound).unwrap();
    commit(&app.root, "copied identity");
    assert!(app
        .validate_incoming(&first, &app.head().unwrap())
        .unwrap_err()
        .contains("duplicate"));
    edit(&app.root, "a new article");
    commit(&app.root, "moved identity");
    let moved = app.head().unwrap();
    app.validate_incoming(&first, &moved).unwrap();
    fs::remove_file(app.root.join("articles/other.md")).unwrap();
    commit(&app.root, "lost identity");
    assert!(app
        .validate_incoming(&moved, &app.head().unwrap())
        .unwrap_err()
        .contains("drop"));
}
