#![cfg(feature = "storage")]

use std::{collections::BTreeMap, fs, path::Path};

use loreforge_core::{
    atlas::{measure, Edit, Shape},
    chronology::{Canon, Category, ChronologyEdit, ChronologyEngine, Moment, Overlap, Severity},
    links::{Resolution, Resolver},
    markdown, metadata,
    workspace::Workspaces,
    Article,
};
use serde_json::Value;

#[test]
fn sample_uses_the_real_indexes_and_cross_module_references() {
    let sandbox = tempfile::tempdir().unwrap();
    let (mut app, _) = Workspaces::open(sandbox.path()).unwrap();
    assert!(!sandbox.path().join("sample-copies").exists());
    let info = app.open_sample(false).unwrap();
    assert!(info.is_sample && !info.is_git);

    let ids = app.search("").unwrap();
    assert!(ids.len() >= 30);
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/sere-basin/articles");
    assert_eq!(ids.len(), fs::read_dir(fixture).unwrap().count());
    let catalog = app.article_catalog().unwrap();
    let resolver = Resolver::new(&catalog);
    assert!(
        matches!(resolver.resolve("The Weir Failure"), Resolution::Found(item) if item.id == "glassbreak")
    );
    assert!(app
        .backlinks("fenward")
        .unwrap()
        .iter()
        .any(|id| id == "start-here"));
    let index = app.metadata_index().unwrap();
    assert!(index.issue.is_none());
    assert_eq!(index.calendars.len(), 2);
    assert!(index
        .tag_index()
        .contains(&("geography/settlements".into(), 4)));

    let mut maps = BTreeMap::new();
    for summary in app.atlas_maps().unwrap() {
        let open = app.atlas_open(&summary.id).unwrap();
        assert!(!open.dirty && !open.conflict);
        let map = open.map;
        let first_tile = app.atlas_tile(&map.asset, 0, 0, 0).unwrap();
        assert!(first_tile.starts_with(b"\x89PNG\r\n\x1a\n"));
        for era in &map.eras {
            assert!(era.layers.len() >= 3);
            let mut measured_line = false;
            let mut measured_territory = false;
            for feature in era.features.values() {
                let stable = feature.article.as_ref().unwrap();
                let slug = app.atlas_article_slug(stable).unwrap();
                assert!(ids.contains(&slug));
                let metrics = measure(&feature.shape, &era.vertices, map.units_per_pixel);
                match feature.shape {
                    Shape::Line(_) => measured_line |= metrics.length > 0.0,
                    Shape::Territory(_) => measured_territory |= metrics.area > 0.0,
                    Shape::Marker(_) => (),
                }
            }
            assert!(measured_line && measured_territory);
        }
        maps.insert(map.id.clone(), map);
    }
    assert_eq!(maps.len(), 2);
    assert!(maps.values().any(|map| map.eras.len() > 1));

    let chronology = app.chronology_open().unwrap().document;
    let engine = ChronologyEngine::new(&chronology).unwrap();
    assert!(engine
        .diagnostics()
        .iter()
        .all(|entry| entry.severity != Severity::Contradiction));
    let date = loreforge_core::chronology::DateRef::Moment {
        moment: Moment {
            axis: "basin".into(),
            tick: "360".parse().unwrap(),
        },
    };
    let charter = engine.convert(&date, "charter", None).unwrap();
    let bell = engine.convert(&date, "bell", None).unwrap();
    assert_eq!((charter.year, charter.day, charter.time), (0, 7, 0));
    assert_eq!((bell.year, bell.day, bell.time), (1, 1, 0));
    assert!(matches!(
        engine.overlap("survey-season", "accord-talks").unwrap(),
        Overlap::Definite
    ));
    assert!(chronology
        .events
        .iter()
        .any(|event| event.canon == Canon::Hypothetical));
    for event in &chronology.events {
        for stable in &event.articles {
            assert!(ids.contains(&app.atlas_article_slug(stable).unwrap()));
        }
        for target in &event.atlas {
            assert!(target.exists_in(&maps[target.map_id()]));
        }
    }
    for state in &chronology.geography {
        assert!(state.target.exists_in(&maps[state.target.map_id()]));
    }
    let new_lock = &chronology
        .geography
        .iter()
        .find(|state| state.id == "new-lock-active")
        .unwrap()
        .target;
    let history = engine.atlas_index(new_lock.map_id());
    let before = Moment {
        axis: "basin".into(),
        tick: "599".parse().unwrap(),
    };
    let after = Moment {
        axis: "basin".into(),
        tick: "600".parse().unwrap(),
    };
    assert!(!history.at(&before).visible(new_lock));
    assert!(history.at(&after).visible(new_lock));

    for id in &ids {
        let article = app.article(id).unwrap();
        let rendered = markdown::render_with_catalog(&article.body, &catalog);
        assert!(!rendered.targets.is_empty());
        assert!(rendered
            .targets
            .iter()
            .all(|link| matches!(resolver.resolve(link), Resolution::Found(_))));
        assert!(
            !app.backlinks(id).unwrap().is_empty(),
            "{id} has no backlinks"
        );
        let data = metadata::read(&article.body).unwrap();
        for tag in &data.tags {
            assert!(index.registry.path(tag).is_some());
        }
        let mut properties: Vec<&Value> = data.properties.values().collect();
        while let Some(p) = properties.pop() {
            match p["type"].as_str().unwrap() {
                "article" => assert!(matches!(
                    resolver.resolve(p["value"].as_str().unwrap()),
                    Resolution::Found(_)
                )),
                "atlas" => {
                    let target: loreforge_core::chronology::AtlasTarget =
                        serde_json::from_value(p["value"].clone()).unwrap();
                    assert!(target.exists_in(&maps[target.map_id()]));
                }
                "date" => assert!(metadata::date_moment(&p["value"], &index.calendars).is_some()),
                "calendar" => assert!(engine.calendar(p["value"].as_str().unwrap()).is_ok()),
                "list" => properties.extend(p["value"].as_array().unwrap()),
                _ => (),
            }
        }
    }
}

#[test]
fn reset_preserves_real_workspace_previous_copy_and_separate_drafts() {
    let sandbox = tempfile::tempdir().unwrap();
    let data = sandbox.path().join("app");
    let real = sandbox.path().join("private-world");
    fs::create_dir(&real).unwrap();
    let (mut app, _) = Workspaces::open(&data).unwrap();
    let real_info = app.select(Some(&real)).unwrap();
    let private = Article {
        id: "private".into(),
        body: "# Private\nOnly in the real world.".into(),
    };
    app.save(private.clone(), None).unwrap();
    let prefs = fs::read(data.join("workspace.json")).unwrap();
    let sample = app.open_sample(false).unwrap();
    assert_ne!(real_info.generation, sample.generation);
    assert!(app.check_generation(real_info.generation).is_err());
    assert!(app.article("private").is_err());
    assert!(app
        .commit_articles("blocked")
        .unwrap_err()
        .contains("disabled"));

    let practice = Article {
        id: "practice".into(),
        body: "# Practice".into(),
    };
    app.save(practice.clone(), None).unwrap();
    let map_id = app.atlas_maps().unwrap()[0].id.clone();
    let map = app.atlas_open(&map_id).unwrap();
    assert!(
        app.atlas_edit(
            &map_id,
            &map.token,
            Edit::RenameEra {
                era: "present".into(),
                name: "Practice survey".into(),
            }
        )
        .unwrap()
        .dirty
    );
    let history = app.chronology_open().unwrap();
    assert!(
        app.chronology_edit(
            &history.token,
            ChronologyEdit::Category {
                category: Category {
                    id: "practice".into(),
                    name: "Practice".into(),
                    color: "#426487".into()
                },
            }
        )
        .unwrap()
        .dirty
    );
    assert_eq!(app.leave_sample().unwrap().path, real_info.path);
    assert_eq!(app.article("private").unwrap(), private);
    assert_eq!(app.open_sample(false).unwrap().path, sample.path);
    assert!(app.atlas_open(&map_id).unwrap().dirty);
    assert!(app.chronology_open().unwrap().dirty);

    let fresh = app.open_sample(true).unwrap();
    assert_ne!(fresh.path, sample.path);
    assert!(app.check_generation(sample.generation).is_err());
    assert!(app.article("practice").is_err());
    assert!(!app.atlas_open(&map_id).unwrap().dirty);
    assert!(!app.chronology_open().unwrap().dirty);
    assert!(Path::new(&sample.path)
        .join("articles/practice.md")
        .is_file());
    assert_eq!(fs::read(data.join("workspace.json")).unwrap(), prefs);

    drop(app);
    let (mut reopened, warning) = Workspaces::open(&data).unwrap();
    assert!(warning.is_none());
    assert_eq!(reopened.info().path, real_info.path);
    assert_eq!(reopened.article("private").unwrap(), private);
    assert_eq!(reopened.open_sample(false).unwrap().path, fresh.path);
}

#[cfg(unix)]
#[test]
fn linked_sample_directory_is_refused_without_touching_its_target() {
    use std::os::unix::fs::symlink;

    let sandbox = tempfile::tempdir().unwrap();
    let data = sandbox.path().join("app");
    let real = sandbox.path().join("real");
    fs::create_dir(&real).unwrap();
    fs::write(real.join("keep"), "this is real work").unwrap();
    let (mut app, _) = Workspaces::open(&data).unwrap();
    symlink(&real, data.join("sample-copies")).unwrap();
    assert!(app.open_sample(false).is_err());
    assert!(app.open_sample(true).is_err());
    assert_eq!(fs::read_dir(&real).unwrap().count(), 1);
    assert!(app.info().is_default);
}

#[test]
fn saved_properties_protect_atlas_and_calendar_targets_even_after_external_edits() {
    use loreforge_core::{
        atlas::DraftAction,
        chronology::{ChronologyAction, Collection},
    };
    use serde_json::json;
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _) = Workspaces::open(dir.path()).unwrap();
    let sample = app.open_sample(false).unwrap();
    let root = Path::new(&sample.path);
    let map = "a0000000000000000000000000000001";
    let history = app.chronology_open().unwrap();
    let mut calendar = history
        .document
        .calendars
        .iter()
        .find(|c| c.id == "bell")
        .unwrap()
        .clone();
    let anchor = metadata::anchor_date(&calendar).unwrap();
    assert_eq!(anchor["date"]["year"], 1);
    assert_eq!(
        metadata::date_moment(&anchor, &history.document.calendars)
            .unwrap()
            .tick,
        calendar.rules[0].anchor
    );
    calendar.id = "archive".into();
    let draft = app
        .chronology_edit(
            &history.token,
            ChronologyEdit::Calendar {
                calendar: calendar.clone(),
            },
        )
        .unwrap();
    let saved = app
        .chronology_action(&draft.token, ChronologyAction::Save)
        .unwrap();
    let mut fields = metadata::ArticleMetadata::default();
    fields.properties.insert("Records".into(),json!({"type":"list","value":[
        {"type":"date","value":metadata::anchor_date(&calendar).unwrap()},
        {"type":"atlas","value":{"kind":"feature","map":map,"era":"present","feature":"amber-quay"}}]}));
    fs::write(
        root.join("articles/external.md"),
        metadata::write("# Register", &fields).unwrap(),
    )
    .unwrap();
    let removal = app
        .chronology_edit(
            &saved.token,
            ChronologyEdit::Remove {
                collection: Collection::Calendar,
                id: "archive".into(),
            },
        )
        .unwrap();
    assert!(app
        .chronology_action(&removal.token, ChronologyAction::Save)
        .unwrap_err()
        .contains("external"));
    assert!(app.chronology_open().unwrap().dirty);
    app.chronology_action(&removal.token, ChronologyAction::Discard)
        .unwrap();
    let open = app.atlas_open(map).unwrap();
    let draft = app
        .atlas_edit(
            map,
            &open.token,
            Edit::DeleteFeature {
                era: "present".into(),
                id: "amber-quay".into(),
            },
        )
        .unwrap();
    let error = app
        .atlas_action(map, &draft.token, DraftAction::Save)
        .unwrap_err();
    assert!(error.contains("linked property"), "{error}");
    assert!(app.atlas_open(map).unwrap().dirty);
    app.atlas_action(map, &draft.token, DraftAction::Discard)
        .unwrap();
    assert_eq!(app.atlas_open(map).unwrap().map, open.map);
}

#[cfg(unix)]
#[test]
fn returning_from_sample_rejects_redirected_regular_root() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _) = Workspaces::open(&dir.path().join("app")).unwrap();
    let root = dir.path().join("regular");
    let other = dir.path().join("elsewhere");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&other).unwrap();
    app.select(Some(&root)).unwrap();
    let sample = app.open_sample(false).unwrap();
    fs::rename(&root, dir.path().join("original")).unwrap();
    std::os::unix::fs::symlink(&other, &root).unwrap();
    assert!(app.leave_sample().is_err());
    assert_eq!(app.info().path, sample.path);
    assert_eq!(fs::read_dir(other).unwrap().count(), 0);
}
