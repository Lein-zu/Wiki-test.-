use std::{fs, path::Path};

use loreforge_core::{
    atlas::{
        article_id, measure, DraftAction, Edit, Feature, MapDoc, Part, Raster, Shape, Style,
        VertexInput,
    },
    workspace::Workspaces,
    Article,
};

fn new(x: f64, y: f64) -> VertexInput {
    VertexInput::New([x, y])
}

fn existing(id: &str) -> VertexInput {
    VertexInput::Existing(id.into())
}

fn feature(name: &str, shape: Shape<VertexInput>) -> Feature<VertexInput> {
    Feature {
        name: name.into(),
        layer: "places".into(),
        article: None,
        style: Style::default(),
        shape,
    }
}

fn put(map: &MapDoc, name: &str, shape: Shape<VertexInput>) -> MapDoc {
    map.apply(Edit::PutFeature {
        era: "present".into(),
        id: None,
        feature: feature(name, shape),
    })
    .unwrap()
}

#[test]
fn planar_territory_holes_parts_shared_edges_and_era_isolation() {
    let map = MapDoc::new(
        "a".repeat(32),
        "Vafige test".into(),
        Raster {
            width: 100,
            height: 100,
        },
    );
    let map = put(
        &map,
        "Western territory",
        Shape::Territory(vec![
            Part {
                outer: vec![
                    new(0.0, 0.0),
                    new(20.0, 0.0),
                    new(20.0, 20.0),
                    new(0.0, 20.0),
                ],
                holes: vec![vec![
                    new(4.0, 4.0),
                    new(8.0, 4.0),
                    new(8.0, 8.0),
                    new(4.0, 8.0),
                ]],
            },
            Part {
                outer: vec![
                    new(40.0, 40.0),
                    new(50.0, 40.0),
                    new(50.0, 50.0),
                    new(40.0, 50.0),
                ],
                holes: vec![],
            },
        ]),
    );
    let era = &map.eras[0];
    let first = &era.features["id-1"];
    let metrics = measure(&first.shape, &era.vertices, 2.0);
    assert_eq!(metrics.area, (400.0 - 16.0 + 100.0) * 4.0);
    assert_eq!(metrics.length, (80.0 + 16.0 + 40.0) * 2.0);
    let map = put(
        &map,
        "Eastern territory",
        Shape::Territory(vec![Part {
            outer: vec![
                existing("id-3"),
                new(30.0, 0.0),
                new(30.0, 20.0),
                existing("id-4"),
            ],
            holes: vec![],
        }]),
    );
    let map = map
        .apply(Edit::ForkEra {
            from: "present".into(),
            name: "Year 3211".into(),
        })
        .unwrap();
    let before = map.eras[0].clone();
    let map = map
        .apply(Edit::SplitEdge {
            era: "era-1".into(),
            from: "id-3".into(),
            to: "id-4".into(),
            point: [21.0, 10.0],
        })
        .unwrap();
    assert!(map.eras[0] == before);
    let past = &map.eras[1];
    let split = past
        .vertices
        .iter()
        .find(|(_, point)| **point == [20.0, 10.0])
        .unwrap()
        .0
        .clone();
    assert_eq!(
        past.features
            .values()
            .filter(|f| f.shape.vertices().any(|id| id == &split))
            .count(),
        2
    );
    let changed = map
        .apply(Edit::MoveVertex {
            era: "era-1".into(),
            id: split.clone(),
            point: [22.0, 10.0],
        })
        .unwrap();
    assert_eq!(changed.eras[1].vertices[&split], [22.0, 10.0]);
    assert!(changed
        .apply(Edit::MoveVertex {
            era: "era-1".into(),
            id: split,
            point: [0.0, 0.0]
        })
        .is_err());
    let overlapping = Edit::PutFeature {
        era: "present".into(),
        id: None,
        feature: feature(
            "invalid",
            Shape::Territory(vec![Part {
                outer: vec![
                    new(0.0, 0.0),
                    new(10.0, 0.0),
                    new(10.0, 10.0),
                    new(0.0, 10.0),
                ],
                holes: vec![vec![new(5.0, 5.0), new(12.0, 5.0), new(5.0, 7.0)]],
            }]),
        ),
    };
    assert!(map.apply(overlapping).is_err());
    let decoded: MapDoc = serde_json::from_str(&serde_json::to_string(&changed).unwrap()).unwrap();
    assert_eq!(changed, decoded);
}

fn png(path: &Path, width: u32, height: u32) {
    // Synthetic raster with distinct edges to expose wrong tile/level calculations.
    let mut encoder = png::Encoder::new(fs::File::create(path).unwrap(), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let mut stream = writer.stream_writer().unwrap();
    for y in 0..height {
        use std::io::Write;
        let row: Vec<_> = (0..width)
            .flat_map(|x| [x as u8, y as u8, 49, 255])
            .collect();
        stream.write_all(&row).unwrap();
    }
    stream.finish().unwrap();
    writer.finish().unwrap();
}

#[test]
fn raster_import_workspace_isolation_and_persistent_edit_history() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("synthetic.png");
    png(&source, 1025, 513);
    let data = dir.path().join("data");
    let (app, _) = Workspaces::open(&data).unwrap();
    let first = app.atlas_import(&source, "Forest".into()).unwrap();
    let second = app.atlas_import(&source, "Coast".into()).unwrap();
    assert_ne!(first.map.id, second.map.id);
    assert_eq!(app.atlas_maps().unwrap().len(), 2);
    let map_id = first.map.id;
    let tile = app.atlas_tile(&map_id, 0, 4, 2).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(&tile))
        .read_info()
        .unwrap();
    let mut bytes = [0; 4];
    let output = reader.next_frame(&mut bytes).unwrap();
    assert_eq!(
        (output.width, output.height, bytes),
        (1, 1, [0, 0, 49, 255])
    );
    assert!(app.atlas_tile(&map_id, 0, 5, 2).is_err());
    assert!(app.atlas_tile("../atlas", 0, 0, 0).is_err());
    let edit = Edit::PutFeature {
        era: "present".into(),
        id: None,
        feature: feature("Crossing", Shape::Marker(new(12.0, 33.0))),
    };
    let changed = app.atlas_edit(&map_id, &first.token, edit.clone()).unwrap();
    assert!(changed.dirty);
    assert!(app.atlas_edit(&map_id, &first.token, edit).is_err());
    drop(app);
    let (mut app, _) = Workspaces::open(&data).unwrap();
    let recovered = app.atlas_open(&map_id).unwrap();
    assert_eq!(changed.token, recovered.token);
    let undone = app
        .atlas_action(&map_id, &recovered.token, DraftAction::Undo)
        .unwrap()
        .unwrap();
    assert!(!undone.dirty && undone.can_redo);
    let redone = app
        .atlas_action(&map_id, &undone.token, DraftAction::Redo)
        .unwrap()
        .unwrap();
    let saved = app
        .atlas_action(&map_id, &redone.token, DraftAction::Save)
        .unwrap()
        .unwrap();
    assert!(!saved.dirty && saved.can_undo);
    let after_save_undo = app
        .atlas_action(&map_id, &saved.token, DraftAction::Undo)
        .unwrap()
        .unwrap();
    assert!(after_save_undo.dirty);
    let other = dir.path().join("other");
    fs::create_dir(&other).unwrap();
    app.select(Some(&other)).unwrap();
    assert!(app.atlas_maps().unwrap().is_empty());
    assert!(app.atlas_open(&map_id).is_err());
    app.select(None).unwrap();
    assert!(app.atlas_open(&map_id).unwrap().dirty);
}

#[test]
fn conflict_recovery_and_stable_markdown_links() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("synthetic.png");
    png(&source, 16, 16);
    let (mut app, _) = Workspaces::open(&dir.path().join("data")).unwrap();
    app.save(
        Article {
            id: "capital".into(),
            body: "# Capital".into(),
        },
        None,
    )
    .unwrap();
    let stable = app.atlas_bind_article("capital").unwrap();
    let article = app.article("capital").unwrap();
    assert_eq!(article_id(&article.body), Some(stable.as_str()));
    assert!(!loreforge_core::markdown::render(&article.body)
        .html
        .contains("loreforge-id"));
    let map = app.atlas_import(&source, "Realm".into()).unwrap();
    let mut marker = feature("Capital", Shape::Marker(new(2.0, 3.0)));
    marker.article = Some(stable.clone());
    let edit = Edit::PutFeature {
        era: "present".into(),
        id: None,
        feature: marker,
    };
    let draft = app.atlas_edit(&map.map.id, &map.token, edit).unwrap();
    let root = Path::new(&app.info().path).to_path_buf();
    fs::rename(
        root.join("articles/capital.md"),
        root.join("articles/uon.md"),
    )
    .unwrap();
    assert_eq!(app.atlas_article_slug(&stable).unwrap(), "uon");
    let metadata = root.join(format!("atlas/maps/{}.json", map.map.id));
    let mut external = map.map.clone();
    external.title = "External revision".into();
    fs::write(&metadata, serde_json::to_vec(&external).unwrap()).unwrap();
    let conflicted = app.atlas_open(&map.map.id).unwrap();
    assert!(conflicted.conflict);
    assert!(app
        .atlas_action(&map.map.id, &draft.token, DraftAction::Save)
        .is_err());
    let copy = app
        .atlas_action(&map.map.id, &draft.token, DraftAction::SaveCopy)
        .unwrap()
        .unwrap();
    assert_ne!(copy.map.id, map.map.id);
    assert_eq!(copy.map.asset, map.map.asset);
    let links = app.atlas_links(&stable, 0).unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].map, copy.map.id);
    let latest = app
        .atlas_action(&map.map.id, &draft.token, DraftAction::Discard)
        .unwrap()
        .unwrap();
    assert_eq!(latest.map, external);
    app.atlas_delete(&latest.map.id, &latest.token).unwrap();
    assert!(app.atlas_tile(&copy.map.asset, 0, 0, 0).is_ok());
    assert_eq!(app.atlas_maps().unwrap().len(), 1);
}

#[cfg(unix)]
#[test]
fn atlas_refuses_symlinked_metadata_and_tile_directories() {
    use std::os::unix::fs::symlink;

    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("synthetic.png");
    png(&source, 16, 16);
    let (app, _) = Workspaces::open(&dir.path().join("data")).unwrap();
    let map = app.atlas_import(&source, "Realm".into()).unwrap();
    let root = Path::new(&app.info().path).to_path_buf();
    let level = root.join(format!("atlas/assets/{}/0", map.map.asset));
    let moved = dir.path().join("tiles");
    fs::rename(&level, &moved).unwrap();
    symlink(&moved, &level).unwrap();
    assert!(app.atlas_tile(&map.map.asset, 0, 0, 0).is_err());
    let metadata = root.join(format!("atlas/maps/{}.json", map.map.id));
    let moved = dir.path().join("map.json");
    fs::rename(&metadata, &moved).unwrap();
    symlink(&moved, &metadata).unwrap();
    assert!(app.atlas_open(&map.map.id).is_err());
}

#[test]
#[ignore = "synthetic high-resolution import benchmark"]
fn imports_8192_by_6144_raster() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("large.png");
    png(&source, 8192, 6144);
    let (app, _) = Workspaces::open(&dir.path().join("data")).unwrap();
    let started = std::time::Instant::now();
    let map = app.atlas_import(&source, "Synthetic world".into()).unwrap();
    eprintln!(
        "Imported 8192 × 6144 into {} tiles in {:?}",
        map.map.raster.tile_count(),
        started.elapsed()
    );
    assert_eq!(map.map.raster.tile_count(), 1025);
    assert!(app.atlas_tile(&map.map.asset, 0, 31, 23).is_ok());
    assert!(app.atlas_tile(&map.map.asset, 5, 0, 0).is_ok());
}
