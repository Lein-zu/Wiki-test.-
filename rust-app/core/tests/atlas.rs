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

#[test]
#[ignore = "synthetic multi-era recovery benchmark"]
fn atlas_workload() {
    use std::time::Instant;
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("map.png");
    png(&source, 2048, 1536);
    let data = dir.path().join("profile");
    let (app, _) = Workspaces::open(&data).unwrap();
    let mut map = app.atlas_import(&source, "Archipelago".into()).unwrap().map;
    let path = data.join(format!("world/atlas/maps/{}.json", map.id));
    let era = &mut map.eras[0];
    for n in 0..3 {
        era.layers.push(loreforge_core::atlas::Layer {
            id: format!("l{n}"),
            name: format!("Layer {n}"),
            visible: n != 2,
        });
    }
    for n in 0..1300 {
        let id = format!("v{n}");
        era.vertices.insert(
            id.clone(),
            [f64::from(n * 73 % 2048), f64::from(n * 97 % 1536)],
        );
        era.features.insert(
            format!("f{n}"),
            Feature {
                name: format!("Port {n}"),
                layer: format!("l{}", n % 3),
                article: None,
                style: Style::default(),
                shape: Shape::Marker(id),
            },
        );
    }
    let ring = |radius: f64, n: u32| {
        (0..n)
            .map(|i| {
                let angle = std::f64::consts::TAU * f64::from(i) / f64::from(n);
                let r = radius * (1.0 + 0.08 * (angle * 23.0).cos());
                new(1024.0 + r * angle.cos(), 768.0 + r * angle.sin())
            })
            .collect()
    };
    map = put(
        &map,
        "Coast",
        Shape::Territory(vec![Part {
            outer: ring(670.0, 768),
            holes: vec![ring(190.0, 128)],
        }]),
    );
    for name in ["Year 1200", "Year 1400"] {
        map = map
            .apply(Edit::ForkEra {
                from: "present".into(),
                name: name.into(),
            })
            .unwrap();
    }
    let bytes = serde_json::to_vec_pretty(&map).unwrap();
    eprintln!(
        "{} bytes, 3 eras × 1,300 markers + 896 polygon vertices",
        bytes.len()
    );
    fs::write(path, bytes).unwrap();
    let id = &map.id;
    let start = Instant::now();
    let mut view = app.atlas_open(id).unwrap();
    eprintln!("open {:?}", start.elapsed());
    let start = Instant::now();
    for n in 1..=6 {
        view = app
            .atlas_edit(
                id,
                &view.token,
                Edit::MoveVertex {
                    era: "era-2".into(),
                    id: "v0".into(),
                    point: [f64::from(n), 0.0],
                },
            )
            .unwrap();
    }
    eprintln!("six journaled moves {:?}", start.elapsed());
    drop(app);
    let start = Instant::now();
    let (app, _) = Workspaces::open(&data).unwrap();
    let view = app.atlas_open(id).unwrap();
    eprintln!("recovery {:?}", start.elapsed());
    assert_eq!(view.map.eras[0].vertices["v0"], [0., 0.]);
    assert_eq!(view.map.eras[2].vertices["v0"], [6., 0.]);
    let start = Instant::now();
    let undo = app
        .atlas_action(id, &view.token, DraftAction::Undo)
        .unwrap()
        .unwrap();
    assert_eq!(undo.map.eras[2].vertices["v0"], [5., 0.]);
    let redo = app
        .atlas_action(id, &undo.token, DraftAction::Redo)
        .unwrap()
        .unwrap();
    assert_eq!(redo.map, view.map);
    eprintln!("undo + redo {:?}", start.elapsed());
}

fn tiny() -> (
    tempfile::TempDir,
    Workspaces,
    loreforge_core::atlas::OpenMap,
) {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("tiny.png");
    png(&source, 16, 16);
    let (app, _) = Workspaces::open(&dir.path().join("data")).unwrap();
    let view = app.atlas_import(&source, "Tiny".into()).unwrap();
    (dir, app, view)
}

fn rename(title: &str) -> Edit {
    Edit::Settings {
        title: title.into(),
        unit: "px".into(),
        units_per_pixel: 1.,
    }
}

#[test]
fn deleting_saved_map_does_not_poison_listing() {
    let (_dir, mut app, view) = tiny();
    let id = &view.map.id;
    let draft = app.atlas_edit(id, &view.token, rename("New")).unwrap();
    let saved = app
        .atlas_action(id, &draft.token, DraftAction::Save)
        .unwrap()
        .unwrap();
    app.atlas_delete(id, &saved.token).unwrap();
    assert!(app.atlas_maps().unwrap().is_empty());
}

#[test]
fn undo_to_saved_state_does_not_resurrect_a_deleted_map() {
    let (dir, app, view) = tiny();
    let id = &view.map.id;
    let draft = app.atlas_edit(id, &view.token, rename("New")).unwrap();
    let undo = app
        .atlas_action(id, &draft.token, DraftAction::Undo)
        .unwrap()
        .unwrap();
    assert!(undo.can_redo && !undo.dirty);
    fs::remove_file(dir.path().join(format!("data/world/atlas/maps/{id}.json"))).unwrap();
    assert!(app.atlas_maps().unwrap().is_empty());
}

#[test]
fn clean_checkpoint_does_not_authorize_deleting_reformatted_metadata() {
    let (dir, mut app, view) = tiny();
    let id = &view.map.id;
    let draft = app.atlas_edit(id, &view.token, rename("New")).unwrap();
    let saved = app
        .atlas_action(id, &draft.token, DraftAction::Save)
        .unwrap()
        .unwrap();
    let path = dir.path().join(format!("data/world/atlas/maps/{id}.json"));
    fs::write(&path, serde_json::to_vec(&saved.map).unwrap()).unwrap();
    assert!(app.atlas_delete(id, &saved.token).is_err());
    assert!(path.exists());
}

#[test]
fn malformed_local_tile_never_reaches_webview() {
    let (dir, app, view) = tiny();
    let asset = &view.map.asset;
    let path = dir
        .path()
        .join(format!("data/world/atlas/assets/{asset}/0/0-0.png"));
    png(&path, 17, 16);
    assert!(app.atlas_tile(asset, 0, 0, 0).is_err());
    fs::write(path, b"\x89PNG\r\n\x1a\ninvalid").unwrap();
    assert!(app.atlas_tile(asset, 0, 0, 0).is_err());
}

#[test]
fn external_duplicate_and_pasted_identity_are_ambiguous() {
    let (dir, mut app, _) = tiny();
    app.save(
        Article {
            id: "here".into(),
            body: "Harbor".into(),
        },
        None,
    )
    .unwrap();
    let id = app.atlas_bind_article("here").unwrap();
    assert_eq!(app.atlas_article_slug(&id).unwrap(), "here");
    let article = app.article("here").unwrap();
    let path = dir.path().join("data/world/articles");
    fs::copy(path.join("here.md"), path.join("copy.md")).unwrap();
    assert!(app.atlas_article_slug(&id).is_err());
    assert!(app.atlas_bind_article("here").is_err());
    fs::remove_file(path.join("copy.md")).unwrap();
    assert!(app
        .save(
            Article {
                id: "copy".into(),
                body: article.body.clone()
            },
            None
        )
        .is_err());
    let double = loreforge_core::atlas::attach_article_id(&article.body, &"a".repeat(32));
    assert!(app
        .save(
            Article {
                id: "copy".into(),
                body: double
            },
            None
        )
        .is_err());
    assert!(!path.join("copy.md").exists());
}

#[test]
fn metadata_rejects_duplicate_keys_and_preserves_fractional_vertices() {
    let (_, _, view) = tiny();
    let mut map = view.map;
    for n in 1..128 {
        map.units_per_pixel = f64::from(n) / 113.;
        let decoded: MapDoc = serde_json::from_slice(&serde_json::to_vec(&map).unwrap()).unwrap();
        assert_eq!(
            decoded.units_per_pixel.to_bits(),
            map.units_per_pixel.to_bits()
        );
    }
    let map = put(&map, "Point", Shape::Marker(new(0., 0.)));
    let json = serde_json::to_string(&map).unwrap();
    let bad = json.replace("\"vertices\":{", "\"vertices\":{\"id-2\":[3,4],");
    assert!(serde_json::from_str::<MapDoc>(&bad).is_err());
}

#[test]
fn geometry_rejects_touches_crossings_and_nested_holes() {
    let map = MapDoc::new(
        "a".repeat(32),
        "Islands".into(),
        Raster {
            width: 32768,
            height: 64,
        },
    );
    let square = |a, b| vec![new(a, a), new(b, a), new(b, b), new(a, b)];
    let check = |outer, holes| {
        map.apply(Edit::PutFeature {
            era: "present".into(),
            id: None,
            feature: feature("Border", Shape::Territory(vec![Part { outer, holes }])),
        })
    };
    for outer in [
        vec![new(0., 0.), new(10., 9.), new(0., 8.), new(10., 0.)],
        vec![new(0., 0.), new(10., 0.), new(3., 0.), new(4., 8.)],
        vec![
            new(0., 0.),
            new(10., 0.),
            new(10., 10.),
            new(5., 0.),
            new(0., 10.),
        ],
    ] {
        assert!(check(outer, vec![]).is_err());
    }
    for holes in [
        vec![square(0., 2.)],
        vec![square(2., 6.), square(3., 4.)],
        vec![square(2., 4.), square(4., 6.)],
    ] {
        assert!(check(square(0., 10.), holes).is_err());
    }
    let mut reversed = square(2., 6.);
    reversed.reverse();
    let islands = check(square(0., 10.), vec![reversed]).unwrap();
    let era = &islands.eras[0];
    assert_eq!(
        measure(&era.features["id-1"].shape, &era.vertices, 0.5).area,
        21.
    );
    let a = [0., 1.];
    let b = [32768., 1.];
    let c = loreforge_core::atlas::project(a, b, [0.0001, 2.]).unwrap();
    assert_eq!(c, [0.0001, 1.]);
    assert!(loreforge_core::atlas::project(a, b, a).is_none());
    assert!(loreforge_core::atlas::project(a, a, b).is_none());
}

#[test]
fn closing_hole_boundary_splits_in_both_directions_across_layers() {
    let (_dir, _app, view) = tiny();
    let map = put(
        &view.map,
        "Mainland",
        Shape::Territory(vec![Part {
            outer: vec![new(0., 0.), new(16., 0.), new(16., 16.), new(0., 16.)],
            holes: vec![vec![new(2., 2.), new(8., 2.), new(8., 8.), new(2., 8.)]],
        }]),
    );
    let map = map
        .apply(Edit::AddLayer {
            era: "present".into(),
            name: "Enclaves".into(),
        })
        .unwrap();
    let mut layer = map.eras[0].layers[1].clone();
    layer.visible = false;
    let map = map
        .apply(Edit::SetLayer {
            era: "present".into(),
            layer: layer.clone(),
        })
        .unwrap();
    let mut enclave = feature(
        "Enclave",
        Shape::Territory(vec![Part {
            outer: vec![
                existing("id-6"),
                existing("id-9"),
                existing("id-8"),
                existing("id-7"),
            ],
            holes: vec![],
        }]),
    );
    enclave.layer = layer.id.clone();
    let map = map
        .apply(Edit::PutFeature {
            era: "present".into(),
            id: None,
            feature: enclave,
        })
        .unwrap();
    let map = map
        .apply(Edit::ForkEra {
            from: "present".into(),
            name: "Past".into(),
        })
        .unwrap();
    let map = map
        .apply(Edit::ShiftLayer {
            era: "present".into(),
            id: layer.id.clone(),
            up: false,
        })
        .unwrap();
    assert_eq!(map.eras[0].layers[0], layer);
    assert_eq!(map.eras[1].layers[1], layer);
    assert!(map
        .apply(Edit::DeleteLayer {
            era: "present".into(),
            id: layer.id
        })
        .is_err());
    let split = map
        .apply(Edit::SplitEdge {
            era: "present".into(),
            from: "id-9".into(),
            to: "id-6".into(),
            point: [2.1, 4.],
        })
        .unwrap();
    let era = &split.eras[0];
    let inserted = era
        .vertices
        .iter()
        .find(|(_, p)| **p == [2., 4.])
        .unwrap()
        .0;
    assert!(era
        .features
        .values()
        .all(|f| f.shape.vertices().any(|v| v == inserted)));
    assert_eq!(split.eras[1], map.eras[1]);
    assert!(split
        .apply(Edit::MoveVertex {
            era: "present".into(),
            id: inserted.clone(),
            point: [0., 4.]
        })
        .is_err());
}

#[test]
fn racing_profiles_keep_both_edits_and_recover_unicode_titles() {
    let (dir, app, view) = tiny();
    let id = &view.map.id;
    let (mut other, _) = Workspaces::open(&dir.path().join("other")).unwrap();
    // Use a neutral folder shared by two separate app profiles.
    let root = dir.path().join("shared");
    fs::create_dir(&root).unwrap();
    fs::rename(dir.path().join("data/world/atlas"), root.join("atlas")).unwrap();
    let mut app = app;
    app.select(Some(&root)).unwrap();
    other.select(Some(&root)).unwrap();
    let draft = app
        .atlas_edit(id, &view.token, rename(&"🌍".repeat(50)))
        .unwrap();
    let competing = other
        .atlas_edit(id, &view.token, rename("Concurrent"))
        .unwrap();
    other
        .atlas_action(id, &competing.token, DraftAction::Save)
        .unwrap();
    assert!(app
        .atlas_action(id, &draft.token, DraftAction::Save)
        .is_err());
    let copy = app
        .atlas_action(id, &draft.token, DraftAction::SaveCopy)
        .unwrap()
        .unwrap();
    assert!(copy.map.title.starts_with("Recovery"));
    assert_eq!(other.atlas_open(id).unwrap().map.title, "Concurrent");
    assert_eq!(app.atlas_open(id).unwrap().map.title, "🌍".repeat(50));
}

#[test]
fn missing_link_and_corrupt_asset_cannot_be_introduced_locally() {
    let (dir, mut app, view) = tiny();
    let mut marker = feature("Missing", Shape::Marker(new(1., 2.)));
    marker.article = Some("f".repeat(32));
    assert!(app
        .atlas_edit(
            &view.map.id,
            &view.token,
            Edit::PutFeature {
                era: "present".into(),
                id: None,
                feature: marker
            }
        )
        .is_err());
    let path = dir.path().join(format!(
        "data/world/atlas/assets/{}/0/0-0.png",
        view.map.asset
    ));
    fs::write(path, [0; 80]).unwrap();
    assert!(app
        .commit_atlas("Invalid")
        .unwrap_err()
        .contains("Invalid atlas tile"));
}

#[test]
fn timeline_links_protect_saved_and_pending_map_targets() {
    use loreforge_core::chronology::{
        AtlasTarget, ChronologyAction, ChronologyEdit, Collection, HistoricalState,
    };

    let (_dir, mut app, view) = tiny();
    let id = &view.map.id;
    let timeline = app.chronology_open().unwrap();
    let state = HistoricalState {
        id: "ownership".into(),
        target: AtlasTarget::Layer {
            map: id.clone(),
            era: "present".into(),
            layer: "places".into(),
        },
        axis: "world".into(),
        from: None,
        until: None,
        name: "Harbors".into(),
        owner: "Council".into(),
        condition: String::new(),
        events: Vec::new(),
    };
    let edit = ChronologyEdit::Geography {
        state: Box::new(state),
    };
    let pending = app.chronology_edit(&timeline.token, edit).unwrap();
    assert!(app.atlas_delete(id, &view.token).is_err());
    let saved = app
        .chronology_action(&pending.token, ChronologyAction::Save)
        .unwrap();
    let add = Edit::AddLayer {
        era: "present".into(),
        name: "New layer".into(),
    };
    let extra = app.atlas_edit(id, &view.token, add).unwrap();
    let remove = Edit::DeleteLayer {
        era: "present".into(),
        id: "places".into(),
    };
    let draft = app.atlas_edit(id, &extra.token, remove).unwrap();
    let unlink = ChronologyEdit::Remove {
        collection: Collection::Geography,
        id: "ownership".into(),
    };
    let pending = app.chronology_edit(&saved.token, unlink).unwrap();
    assert!(app
        .atlas_action(id, &draft.token, DraftAction::Save)
        .is_err());
    assert_eq!(app.atlas_open(id).unwrap().token, draft.token);
    app.chronology_action(&pending.token, ChronologyAction::Save)
        .unwrap();
    let published = app
        .atlas_action(id, &draft.token, DraftAction::Save)
        .unwrap()
        .unwrap();
    assert!(!published.dirty);
    app.atlas_delete(id, &published.token).unwrap();
}

#[test]
fn deleting_upgraded_map_preserves_raster_tiles() {
    use loreforge_core::atlas::vector::Request;
    let (_dir, mut app, view) = tiny();
    let tile = app.atlas_tile(&view.map.asset, 0, 0, 0).unwrap();
    let vector = app
        .plan_vector(Request::Upgrade {
            map: view.map.id.clone(),
            expected: view.token,
        })
        .unwrap();
    app.atlas_delete(&vector.map, &vector.token).unwrap();
    assert!(app.atlas_maps().unwrap().is_empty());
    assert_eq!(app.atlas_tile(&view.map.asset, 0, 0, 0).unwrap(), tile);
}
