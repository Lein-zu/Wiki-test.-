use loreforge_core::atlas::{
    measure,
    vector::{path::*, scene::Index, *},
    MapDoc, Shape,
};
fn sample() -> MapV2 {
    MapV2::parse(include_bytes!("../../docs/vector-editor/example-map.json")).unwrap()
}
#[test]
fn schema_migration_and_legacy_shared_edge() {
    let m: MapDoc = serde_json::from_str(include_str!(
        "../fixtures/sere-basin/maps/a0000000000000000000000000000001.json"
    ))
    .unwrap();
    let doc = MapV2::migrate(&m).unwrap();
    let (after, _) = doc
        .apply(
            "present",
            Command::SplitEdge {
                from: "v-11".into(),
                to: "v-12".into(),
                point: [357.5, 256.],
            },
        )
        .unwrap();
    assert_eq!(after.eras[1], doc.eras[1]);
    let e = &after.eras[0];
    let id = e
        .vertices
        .iter()
        .find(|(_, v)| **v == [357.5, 256.])
        .unwrap()
        .0;
    for k in ["reed-compact", "vesper-league"] {
        let s = e.items[k].shape().unwrap();
        assert!(s.vertices().any(|v| v == id));
        let before = &m.eras[0];
        let a = measure(&before.features[k].shape, &before.vertices, 1.);
        let b = measure(s, &e.vertices, 1.);
        assert!((a.area - b.area).abs() < 1e-8 && (a.length - b.length).abs() < 1e-8);
    }
    assert_eq!(MapV2::parse(&after.bytes().unwrap()).unwrap(), after);
}
#[test]
fn lock_topology_and_rejections() {
    let mut d = sample();
    let mv = Command::MoveVertex {
        id: "b".into(),
        point: [51., 1.],
    };
    assert!(d.apply("present", mv.clone()).is_ok());
    d.eras[0].items.get_mut("west").unwrap().locked = true;
    assert!(d.apply("present", mv).is_err());
    assert!(d
        .apply(
            "present",
            Command::MoveVertex {
                id: "e".into(),
                point: [50., 50.]
            }
        )
        .is_err());
    assert!(MapV2::parse(br#"{"version":2,"version":2}"#).is_err());
    d.eras[0].roots.push("claims".into());
    assert!(d.validate().is_err());
}
#[test]
fn transforms_and_curve_splits() {
    for n in 1..=2000 {
        let f = f64::from(n);
        let m = transform([15., 5.], [f, -f], f, [0.2 + f / 1000., 1.4]);
        let p = [f * 0.01, 0.001];
        assert!(loreforge_core::atlas::dist(p, map(inverse(m).unwrap(), map(m, p))) < 1e-9);
    }
    assert!(inverse([0.; 6]).is_err());
    let mut ellipse = Contour::ellipse([50., 25.], [20., 10.]);
    let a = ellipse.flatten(0.01).unwrap();
    ellipse.insert(0, 0.5).unwrap();
    assert_eq!(a, ellipse.flatten(0.01).unwrap());
}
#[test]
fn boolean_and_cut_area() {
    let d = sample();
    let (m, keys) = d
        .apply(
            "present",
            Command::Boolean {
                a: "west".into(),
                b: "east".into(),
                mode: "union".into(),
            },
        )
        .unwrap();
    let e = &m.eras[0];
    assert_eq!(
        measure(e.items[&keys[0]].shape().unwrap(), &e.vertices, 1.).area,
        5000.
    );
    let (m, keys) = d
        .apply(
            "present",
            Command::Subdivide {
                item: "west".into(),
                cutter: vec![[0., 25.], [50., 25.]],
            },
        )
        .unwrap();
    let e = &m.eras[0];
    assert_eq!(keys.len(), 2);
    let ring = |k: &String| match e.items[k].shape().unwrap() {
        Shape::Territory(p) => p[0].outer.clone(),
        _ => panic!(),
    };
    assert_eq!(
        ring(&keys[0])
            .iter()
            .filter(|v| ring(&keys[1]).contains(v))
            .count(),
        2
    );
    assert!(scene::hit(e, "west", [25., 25.], 0.1));
    assert!(!scene::hit(e, "east", [25., 25.], 0.1));
    assert!(Index::new(e)
        .unwrap()
        .query([1., 1., 2., 2.])
        .iter()
        .all(|r| r.id != "east"));
}
use loreforge_core::{atlas::Raster, workspace::Workspaces};
fn history(view: &View, action: &str) -> Request {
    Request::History {
        map: view.map.clone(),
        expected: view.token.clone(),
        action_kind: action.into(),
    }
}
fn draw(view: &View) -> Request {
    Request::Edit {
        map: view.map.clone(),
        expected: view.token.clone(),
        era: "present".into(),
        command: Box::new(Command::Create {
            layer: "places".into(),
            name: "Côte".into(),
            art: Art::Path {
                contours: vec![Contour::ellipse([40., 30.], [10., 20.])],
                rule: "evenodd".into(),
            },
            ink: Ink::default(),
        }),
    }
}
#[test]
fn recovery_replay_conflict_and_copy() {
    let home = tempfile::tempdir().unwrap();
    let (w, _) = Workspaces::open(home.path()).unwrap();
    let a = w
        .vector(Request::New {
            title: "World".into(),
            extent: Raster {
                width: 100,
                height: 100,
            },
        })
        .unwrap();
    let mut raw = a.change.text.clone();
    let original = raw.clone();
    let b = w.vector(draw(&a)).unwrap();
    b.change.apply(&mut raw).unwrap();
    assert!(w.vector(draw(&a)).is_err());
    drop(w);
    let (w, _) = Workspaces::open(home.path()).unwrap();
    let open = || w.vector(Request::Open { map: a.map.clone() }).unwrap();
    assert_eq!(open().change.text, raw);
    let u = w.vector(history(&b, "undo")).unwrap();
    assert!(!u.dirty);
    assert_eq!(open().change.text, original);
    let r = w.vector(history(&u, "redo")).unwrap();
    assert_eq!(open().change.text, raw);
    let path = home.path().join(format!("world/atlas/maps/{}.json", a.map));
    std::fs::write(&path, &raw).unwrap();
    assert!(!open().dirty);
    assert!(w.vector(draw(&r)).is_err());
    let s = w.vector(draw(&open())).unwrap();
    std::fs::write(&path, format!("{raw} ")).unwrap();
    assert!(open().conflict);
    assert!(w.vector(history(&s, "save")).is_err());
    let copy = w.vector(history(&s, "copy")).unwrap();
    assert_ne!(copy.map, s.map);
    assert!(open().dirty);
    w.vector(history(&s, "discard")).unwrap();
    assert!(!open().dirty);
}
#[test]
fn sample_upgrade_keeps_links_and_blocks_deletion() {
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    w.open_sample(true).unwrap();
    let id = "a0000000000000000000000000000002";
    let v = w.atlas_open(id).unwrap();
    let old = w.atlas_targets(id).unwrap();
    let new = w
        .vector(Request::Upgrade {
            map: id.into(),
            expected: v.token,
        })
        .unwrap();
    let after = w.atlas_targets(id).unwrap();
    assert_eq!(after.eras[0].layers.len(), old.eras[0].layers.len() + 1);
    assert!(old.eras[0].layers.is_subset(&after.eras[0].layers));
    assert_eq!(
        serde_json::to_value(&old.eras[0].features).unwrap(),
        serde_json::to_value(&after.eras[0].features).unwrap()
    );
    assert!(w
        .vector(Request::Edit {
            map: id.into(),
            expected: new.token,
            era: "present".into(),
            command: Box::new(Command::Remove {
                items: vec!["new-lock".into()]
            })
        })
        .is_err());
    assert_eq!(
        w.atlas_maps().unwrap().iter().filter(|m| m.vector).count(),
        1
    );
}
#[test]
fn exchange_adversarial_and_round_trip() {
    let doc = sample();
    let wrap = |body: &str| {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50">{body}</svg>"#)
    };
    let source = wrap(
        r##"<g transform="translate(1 2)" stroke="#abc" stroke-dasharray="2 3"><path fill="url(#sky)" opacity="0.4" d="M0 1q2 2 3 3l4 5C6 8 3 2 0 1Z"/><text x="5" y="7">Hill &amp; Vale</text></g><defs><linearGradient id="sky" gradientUnits="userSpaceOnUse" x1="0" x2="20" y1="0" y2="0"><stop offset="0" stop-color="#000"/><stop offset="1" stop-color="#ffaabb"/></linearGradient></defs>"##,
    );
    let blank = MapV2::blank(doc.id.clone(), "Proof".into(), doc.extent);
    let (a, ids) = exchange::import(&blank, "present", &source).unwrap();
    assert_eq!(ids.len(), 2);
    let out = exchange::export(&a, "present").unwrap();
    assert!(!out.contains(&a.id));
    assert!(out.contains("Hill &amp; Vale"));
    let (b, new) = exchange::import(&blank, "present", &out).unwrap();
    for (x, y) in ids.iter().zip(new) {
        let pair = |m: &MapV2, key: &str| {
            let e = &m.eras[0];
            let it = &e.items[key];
            (
                it.geometry.clone(),
                it.opacity,
                e.styles[it.style.as_ref().unwrap()].clone(),
            )
        };
        assert_eq!(pair(&a, x), pair(&b, &y))
    }
    for s in [
        r#"<path d="M0 0L1 1" onclick="alert()"/>"#,
        r#"<script/>"#,
        r#"<image href="file:///etc"/>"#,
        r#"<g style="fill:red"/>"#,
        r#"<path d="M0 0A2 3 0 1 0 1 1"/>"#,
        r#"<path d="M0 0L1e9999 1"/>"#,
        r#"<text>&bad;</text>"#,
        r#"<g id="a" id="a"/>"#,
        r#"<g xmlns="x"/>"#,
        r#"<path fill="url(http://example)" d="M0 0L1 1"/>"#,
        r#"<g transform="scale(0)"/>"#,
        r#"<use/>"#,
        "<g>",
        "</svg>",
    ] {
        let hostile = wrap(&format!("<line x2=\"4\"/>{s}"));
        assert!(
            exchange::import(&blank, "present", &hostile).is_err(),
            "{s}"
        )
    }
    for s in [
        format!("<!DOCTYPE svg>{source}"),
        source.repeat(2),
        wrap(&"<g>".repeat(50)),
        wrap(&format!("<path d=\"M0 0L{} 0\"/>", "1".repeat(65))),
    ] {
        assert!(exchange::import(&blank, "present", &s).is_err())
    }
}
#[test]
fn plan_is_private_single_use_and_revision_bound() {
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let v = w.vector(Request::Practice).unwrap();
    let preview = || Request::Plan {
        map: v.map.clone(),
        expected: v.token.clone(),
        era: "present".into(),
        command: Box::new(Command::Layer {
            parent: None,
            name: "Proof".into(),
        }),
    };
    let a = w.plan_vector(preview()).unwrap();
    assert!(
        !w.vector(Request::Open { map: v.map.clone() })
            .unwrap()
            .dirty
    );
    let recent = w.plan_vector(preview()).unwrap();
    assert_ne!(a.token, recent.token);
    let apply = Request::Apply {
        receipt: recent.token,
    };
    assert!(w.plan_vector(apply.clone()).unwrap().dirty);
    assert!(w.plan_vector(apply).is_err());
    assert!(w.plan_vector(preview()).is_err());
}
#[test]
#[ignore = "release workload"]
fn roads() {
    use std::time::Instant;
    let mut doc = MapV2::blank(
        sample().id,
        "Routes".into(),
        Raster {
            width: 12000,
            height: 8000,
        },
    );
    let e = &mut doc.eras[0];
    e.styles.insert(
        "road".into(),
        Ink {
            fill: Paint::None,
            ..Ink::default()
        },
    );
    for i in 0..30000 {
        let key = format!("road{i}");
        let p = (0..10)
            .map(|k| {
                [
                    (i % 200 * 60 + k * 5) as f64,
                    (i / 200 * 50 + k % 3 * 5) as f64,
                ]
            })
            .collect();
        e.items.insert(
            key.clone(),
            Item::art(
                "Routes".into(),
                Art::Path {
                    contours: vec![Contour::line(p, false)],
                    rule: "evenodd".into(),
                },
                Some("road".into()),
            ),
        );
        e.layers
            .get_mut("places")
            .unwrap()
            .children
            .push(Child::new("item", &key));
    }
    let now = Instant::now();
    let bytes = doc.bytes().unwrap();
    let encode = now.elapsed();
    drop(doc);
    let now = Instant::now();
    let loaded = MapV2::parse(&bytes).unwrap();
    let parse = now.elapsed();
    let now = Instant::now();
    let idx = Index::new(&loaded.eras[0]).unwrap();
    let index = now.elapsed();
    let now = Instant::now();
    let mut hits = 0;
    for i in 0..100 {
        let x = i as f64 * 100.;
        hits += idx.query([x, 1000., x + 1200., 1800.]).len()
    }
    let query = now.elapsed();
    let now = Instant::now();
    let _next = loaded
        .apply(
            "present",
            Command::Transform {
                items: vec!["road1".into()],
                matrix: [1., 0., 0., 1., 1., 1.],
                detach: false,
            },
        )
        .unwrap();
    let edit = now.elapsed();
    let mem = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    println!("30k objects / 300k knots {} bytes. Encode {encode:?}, parse {parse:?}, index {index:?}, 100 queries {hits} hits {query:?}, transform {edit:?}, {:?}",bytes.len(),mem.lines().find(|s|s.starts_with("VmHWM")));
}
#[test]
fn sketch_cas_and_damage_detection() {
    let home = tempfile::tempdir().unwrap();
    let (w, _) = Workspaces::open(home.path()).unwrap();
    let v = w.vector(Request::Practice).unwrap();
    let sketch = SketchData {
        origin: v.token.clone(),
        tool: "Pen".into(),
        layer: "base".into(),
        name: "Road".into(),
        knots: vec![Knot::corner([1., 2.])],
    };
    let replace = SketchAction::Replace {
        previous: None,
        data: sketch.clone(),
    };
    let saved = w.vector_sketch(&v.map, "present", replace.clone()).unwrap();
    assert!(w.vector_sketch(&v.map, "present", replace).is_err());
    drop(w);
    let (w, _) = Workspaces::open(home.path()).unwrap();
    let got = w
        .vector_sketch(&v.map, "present", SketchAction::Read)
        .unwrap();
    assert_eq!(saved.digest, got.digest);
    assert_eq!(got.data.unwrap(), sketch);
    w.vector_sketch(
        &v.map,
        "present",
        SketchAction::Clear {
            previous: saved.digest.unwrap(),
        },
    )
    .unwrap();
    assert_eq!(
        w.vector_sketch(&v.map, "present", SketchAction::Read)
            .unwrap()
            .data,
        None
    );
    let applied = w
        .vector(Request::Edit {
            map: v.map.clone(),
            expected: v.token,
            era: "present".into(),
            command: Box::new(Command::Layer {
                parent: None,
                name: "New".into(),
            }),
        })
        .unwrap();
    let dir = std::fs::read_dir(home.path().join("atlas-recovery-v2"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
        .join(&v.map);
    let head: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("head.json")).unwrap()).unwrap();
    std::fs::write(dir.join(head["patches"][0].as_str().unwrap()), "partial").unwrap();
    assert!(w.vector(history(&applied, "save")).is_err());
    assert_eq!(
        std::fs::read_to_string(home.path().join(format!("world/atlas/maps/{}.json", v.map)))
            .unwrap(),
        v.change.text
    );
}
#[test]
fn canonical_history_properties() {
    let home = tempfile::tempdir().unwrap();
    let (w, _) = Workspaces::open(home.path()).unwrap();
    let mut view = w.vector(Request::Practice).unwrap();
    let mut expected = vec![view.change.text.clone()];
    let mut seed = 19_u32;
    for n in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let next = w
            .vector(Request::Edit {
                map: view.map.clone(),
                expected: view.token.clone(),
                era: "present".into(),
                command: Box::new(Command::Settings {
                    title: format!("Río {} {n}", "Δ".repeat((seed % 26) as usize)),
                    unit: "league".into(),
                    units_per_pixel: 0.01 + (seed as f64) / 1e7,
                }),
            })
            .unwrap();
        let mut raw = expected.last().unwrap().clone();
        next.change.apply(&mut raw).unwrap();
        let doc = MapV2::parse(raw.as_bytes()).unwrap();
        assert_eq!(doc.bytes().unwrap(), raw.as_bytes());
        expected.push(raw);
        view = next;
    }
    let mut raw = expected.last().unwrap().clone();
    for (action, index) in (0..16)
        .rev()
        .map(|i| ("undo", i))
        .chain((1..17).map(|i| ("redo", i)))
    {
        view = w.vector(history(&view, action)).unwrap();
        view.change.apply(&mut raw).unwrap();
        assert_eq!(raw, expected[index]);
    }
    let s = w.vector(history(&view, "save")).unwrap();
    let file = home.path().join(format!("world/atlas/maps/{}.json", s.map));
    std::fs::write(file, format!("{raw} ")).unwrap();
    assert!(w.vector(history(&s, "undo")).is_err());
}
#[test]
fn file_import_and_no_clobber() {
    let home = tempfile::tempdir().unwrap();
    let external = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let view = w
        .vector(Request::New {
            title: "River".into(),
            extent: Raster {
                width: 100,
                height: 100,
            },
        })
        .unwrap();
    let source = external.path().join("test.svg");
    let out = external.path().join("out.svg");
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><path d="M2 2L8 8" fill="none" stroke="#fff"/></svg>"##;
    std::fs::write(&source, svg).unwrap();
    let p = w
        .vector_file(&view.map, &view.token, "present", "svg", &source)
        .unwrap();
    assert!(!w.atlas_maps().unwrap()[0].recovery);
    let applied = w.plan_vector(Request::Apply { receipt: p.token }).unwrap();
    let publish = |w: &mut Workspaces, path: &std::path::Path| {
        w.vector_file(&view.map, &applied.token, "present", "export", path)
    };
    publish(&mut w, &out).unwrap();
    assert!(publish(&mut w, &source).is_err());
    assert_eq!(std::fs::read_to_string(&source).unwrap(), svg);
    assert!(publish(&mut w, &home.path().join("world/test.svg")).is_err());
    assert!(!w.vector(history(&applied, "undo")).unwrap().dirty);
}
#[test]
fn canvas_fill_hit_respects_winding_and_open_contours() {
    let mut m = sample();
    let e = &mut m.eras[0];
    let ring = |lo, hi| Contour::line(vec![[lo, lo], [hi, lo], [hi, hi], [lo, hi]], true);
    for (rule, expected) in [("nonzero", true), ("evenodd", false)] {
        let art = Art::Path {
            contours: vec![ring(0., 40.), ring(10., 30.)],
            rule: rule.into(),
        };
        e.items.insert(
            "test".into(),
            Item::art("Test".into(), art, Some("land".into())),
        );
        assert_eq!(scene::hit(e, "test", [20., 20.], 0.01), expected);
    }
    let mut open = ring(0., 40.);
    open.closed = false;
    e.items.get_mut("test").unwrap().geometry = Geometry::Art(Art::Path {
        contours: vec![open],
        rule: "evenodd".into(),
    });
    assert!(scene::hit(e, "test", [20., 20.], 0.01));
    e.styles.get_mut("land").unwrap().fill = Paint::None;
    assert!(!scene::hit(e, "test", [20., 20.], 0.01));
    assert!(!scene::pick(e, "test", [20., 20.], 0.01));
    e.items.get_mut("test").unwrap().geometry = Geometry::Art(Art::Path {
        contours: vec![ring(0., 40.), ring(10., 30.)],
        rule: "evenodd".into(),
    });
    assert!(scene::pick(e, "test", [5., 5.], 0.01));
    assert!(!scene::hit(e, "test", [5., 5.], 0.01));
    assert!(!scene::pick(e, "test", [20., 20.], 0.01));
}
// Deterministic generated overlap widths, so every failure is reproducible.
#[test]
fn overlay_area_identities_and_input_immutability() {
    let mut seed = 417_u32;
    let d = sample();
    for _ in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let shift = f64::from(seed % 49 + 1);
        let (m, _) = d
            .apply(
                "present",
                Command::Transform {
                    items: vec!["east".into()],
                    matrix: transform([0.; 2], [-shift, 0.], 0., [1.; 2]),
                    detach: true,
                },
            )
            .unwrap();
        let before = &m.eras[0];
        for (mode, expected) in [
            ("union", 5000. - 50. * shift),
            ("intersection", 50. * shift),
            ("subtraction", 2500. - 50. * shift),
        ] {
            let (result, created) = m
                .apply(
                    "present",
                    Command::Boolean {
                        a: "west".into(),
                        b: "east".into(),
                        mode: mode.into(),
                    },
                )
                .unwrap();
            let after = &result.eras[0];
            for key in ["west", "east"] {
                assert_eq!(before.items[key], after.items[key]);
            }
            let item = &after.items[&created[0]];
            assert_eq!(
                measure(item.shape().unwrap(), &after.vertices, 1.).area,
                expected
            );
            assert!(item.article().is_none());
            assert!(item.semantic.as_ref().unwrap().properties.is_empty());
        }
    }
}

#[test]
fn promotion_preserves_identity_and_rejects_a_crossed_ring() {
    let original = sample();
    let create = |contours| {
        original
            .apply(
                "present",
                Command::Create {
                    layer: "base".into(),
                    name: "Islands".into(),
                    art: Art::Path {
                        contours,
                        rule: "evenodd".into(),
                    },
                    ink: Ink::default(),
                },
            )
            .unwrap()
    };
    let promote = |item| Command::Promote {
        item,
        share: false,
        tolerance: 0.1,
        semantic: Semantic {
            category: "forest".into(),
            article: None,
            properties: Default::default(),
        },
    };
    let r = |x, y, d| Contour::line(vec![[x, y], [x + d, y], [x + d, y + d], [x, y + d]], true);
    let (m, ids) = create(vec![r(2., 2., 20.), r(5., 5., 5.), r(30., 10., 10.)]);
    let (p, _) = m.apply("present", promote(ids[0].clone())).unwrap();
    let e = &p.eras[0];
    let s = e.items[&ids[0]].shape().unwrap();
    assert_eq!(measure(s, &e.vertices, 1.).area, 475.);
    assert!(!scene::hit(e, &ids[0], [7., 7.], 0.01));
    assert!(scene::hit(e, &ids[0], [34., 14.], 0.01));
    assert_eq!(MapV2::parse(&p.bytes().unwrap()).unwrap(), p);
    let (m, ids) = create(vec![Contour::line(
        vec![[0., 0.], [5., 8.], [7., 0.], [0., 6.]],
        true,
    )]);
    assert!(m.apply("present", promote(ids[0].clone())).is_err());
    assert!(m.eras[0].items[&ids[0]].semantic.is_none());
}
/// Delivery workload B, native portion. Generate authoritative shared-table
/// geometry, including the full vertex identifiers and all twelve layers.
#[test]
#[ignore = "release scale measurement, run alone to isolate RSS"]
fn dense_semantic_roads() {
    use std::time::Instant;
    let doc = road_map(30000);
    let t = Instant::now();
    let data = doc.bytes().unwrap();
    let encode = t.elapsed();
    drop(doc);
    let t = Instant::now();
    let parsed = MapV2::parse(&data).unwrap();
    let load = t.elapsed();
    let t = Instant::now();
    let index = Index::new(&parsed.eras[0]).unwrap();
    let build = t.elapsed();
    assert_eq!(index.query([0., 0., 16384., 16384.]).len(), 30000);
    let mut times = Vec::new();
    for i in 0..105 {
        let x = f64::from(i * 100);
        let t = Instant::now();
        let hits = index.query([x, 2000., x + 2048., 4048.]);
        let elapsed = t.elapsed();
        assert!(hits.len() > 500);
        if i >= 5 {
            times.push(elapsed)
        }
    }
    times.sort_unstable();
    let t = Instant::now();
    let (edited, _) = parsed
        .apply(
            "present",
            Command::MoveVertex {
                id: format!("{:016x}", 1001),
                point: [8005., 5.],
            },
        )
        .unwrap();
    let edit = t.elapsed();
    let raw = String::from_utf8(data).unwrap();
    let next = String::from_utf8(edited.bytes().unwrap()).unwrap();
    let change = Change::between(&raw, &next);
    let payload = serde_json::to_vec(&change).unwrap().len();
    let memory = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    println!("B: {} bytes, encode {encode:?}, load {load:?}, tree {build:?}, query p50 {:?} p95 {:?} p99 {:?}, move {edit:?}, delta {payload} bytes, {:?}",raw.len(),times[49],times[94],times[98],memory.lines().find(|s|s.starts_with("VmHWM")));
}

fn road_map(n: u32) -> MapV2 {
    let mut doc = MapV2::blank(
        sample().id,
        "Dense routes".into(),
        Raster {
            width: 16384,
            height: 16384,
        },
    );
    let e = &mut doc.eras[0];
    e.roots.clear();
    e.layers.clear();
    for i in 0..12 {
        let key = format!("roads-{i}");
        e.roots.push(key.clone());
        e.layers.insert(key, Container::new(format!("Roads {i}")));
    }
    e.styles.insert(
        "roads".into(),
        Ink {
            label: true,
            fill: Paint::None,
            ..Ink::default()
        },
    );
    for i in 0..n {
        let key = format!("{i:032x}");
        let mut line = Vec::new();
        for k in 0..10 {
            let vertex = format!("{:016x}", 10 * i + k);
            e.vertices.insert(
                vertex.clone(),
                [
                    f64::from(80 * (i % 200) + 4 * k),
                    f64::from(100 * (i / 200) + 4 * (k % 2)),
                ],
            );
            line.push(vertex);
        }
        e.layers
            .get_mut(&e.roots[(i % 12) as usize])
            .unwrap()
            .children
            .push(Child::new("item", &key));
        e.items.insert(
            key,
            Item {
                name: format!("R{i}"),
                locked: false,
                visible: true,
                opacity: 1.,
                style: Some("roads".into()),
                semantic: Some(Semantic {
                    category: "road".into(),
                    article: None,
                    properties: Default::default(),
                }),
                geometry: Geometry::Geo(Shape::Line(line)),
            },
        );
    }
    doc
}
fn ticks() -> u64 {
    std::fs::read_to_string("/proc/self/stat")
        .unwrap_or_default()
        .split_whitespace()
        .skip(13)
        .take(2)
        .filter_map(|s| s.parse::<u64>().ok())
        .sum()
}
#[test]
#[ignore = "release workspace profile, run alone"]
fn desktop_route() {
    use std::{fs, time::Instant};
    let n = std::env::var("PROFILE_N")
        .unwrap_or_else(|_| "30000".into())
        .parse()
        .unwrap();
    let reps = std::env::var("REPS")
        .unwrap_or_else(|_| "1".into())
        .parse::<usize>()
        .unwrap();
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let doc = road_map(n);
    let id = doc.id.clone();
    let start = Instant::now();
    let copy = doc.clone();
    let clone = start.elapsed();
    drop(copy);
    let t = Instant::now();
    doc.validate().unwrap();
    let valid = t.elapsed();
    let t = Instant::now();
    let bytes = doc.bytes().unwrap();
    let encode = t.elapsed();
    drop(doc);
    let t = Instant::now();
    let d = MapV2::parse(&bytes).unwrap();
    let parse = t.elapsed();
    let t = Instant::now();
    let idx = Index::new(&d.eras[0]).unwrap();
    let index = t.elapsed();
    let mut queries = vec![];
    for i in 0..100 {
        let x = f64::from(i * 100);
        let t = Instant::now();
        std::hint::black_box(idx.query([x, 0., x + 2048., 2048.]));
        queries.push(t.elapsed());
    }
    queries.sort_unstable();
    drop(idx);
    drop(d);
    let dir = home.path().join("world/atlas/maps");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{id}.json"));
    fs::write(&file, &bytes).unwrap();
    drop(bytes);
    let open = || Request::Open { map: id.clone() };
    let t = Instant::now();
    let mut v = w.plan_vector(open()).unwrap();
    let load = t.elapsed();
    let mut raw = std::mem::take(&mut v.change.text);
    println!("N={n} clone={clone:?} validate={valid:?} encode={encode:?} parse={parse:?} index={index:?} query={:?}/{:?}/{:?} open={load:?}",queries[49],queries[94],queries[98]);
    let mut times = vec![];
    let cpu = ticks();
    let session = Instant::now();
    for j in 0..reps {
        let k = (j as u32 * 7919 + 100) % n;
        let t = Instant::now();
        let p = w
            .plan_vector(Request::Plan {
                map: id.clone(),
                era: "present".into(),
                expected: v.token.clone(),
                command: Box::new(Command::MoveVertex {
                    id: format!("{:016x}", k * 10 + 1),
                    point: [
                        f64::from(80 * (k % 200) + 5),
                        f64::from(100 * (k / 200) + 5 + (j as u32 / n) % 2),
                    ],
                }),
            })
            .unwrap();
        let plan = t.elapsed();
        let a = Instant::now();
        v = w.plan_vector(Request::Apply { receipt: p.token }).unwrap();
        let apply = a.elapsed();
        times.push(t.elapsed());
        if j == 0 || j == 1 || j == 64 || j + 1 == reps {
            println!("edit {j}: plan={plan:?} apply={apply:?}");
        }
        v.change.apply(&mut raw).unwrap();
    }
    let elapsed = session.elapsed();
    let cpu = ticks() - cpu;
    times.sort_unstable();
    let q = |p: usize| times[(p * reps).div_ceil(100) - 1];
    println!(
        "edits {reps} p50={:?} p95={:?} p99={:?} max={:?} wall={elapsed:?} cpu_ticks={cpu}",
        q(50),
        q(95),
        q(99),
        q(100)
    );
    let t = Instant::now();
    v = w.plan_vector(history(&v, "undo")).unwrap();
    let undo = t.elapsed();
    let t = Instant::now();
    v = w.plan_vector(history(&v, "redo")).unwrap();
    let redo = t.elapsed();
    drop(w);
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let t = Instant::now();
    let r = w.plan_vector(open()).unwrap();
    let restart = t.elapsed();
    assert_eq!(r.token, v.token);
    assert!(raw == r.change.text);
    drop(r);
    let t = Instant::now();
    w.plan_vector(history(&v, "save")).unwrap();
    let save = t.elapsed();
    assert!(fs::read_to_string(file).unwrap() == raw);
    let mem = fs::read_to_string("/proc/self/status").unwrap_or_default();
    println!(
        "undo={undo:?} redo={redo:?} restart={restart:?} save={save:?} {:?}",
        mem.lines().find(|s| s.starts_with("VmHWM"))
    );
}
fn move_plan(v: &View, era: &str, id: &str, point: [f64; 2]) -> Request {
    Request::Plan {
        map: v.map.clone(),
        expected: v.token.clone(),
        era: era.into(),
        command: Box::new(Command::MoveVertex {
            id: id.into(),
            point,
        }),
    }
}
#[test]
fn resident_shared_moves_match_full_transactions_and_restart() {
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let mut v = w.plan_vector(Request::Practice).unwrap();
    let mut raw = v.change.text.clone();
    let mut doc = MapV2::parse(raw.as_bytes()).unwrap();
    let original = raw.clone();
    for n in 0..85 {
        let point = [48. + f64::from(n % 11) / 3., 1.];
        let p = w.plan_vector(move_plan(&v, "present", "b", point)).unwrap();
        assert_eq!(p.vertex.as_ref().unwrap().owners.len(), 2);
        assert!(p.change.text.len() < 64);
        let before = raw.clone();
        doc = doc
            .apply(
                "present",
                Command::MoveVertex {
                    id: "b".into(),
                    point,
                },
            )
            .unwrap()
            .0;
        v = w.plan_vector(Request::Apply { receipt: p.token }).unwrap();
        assert_eq!(p.change, v.change);
        v.change.apply(&mut raw).unwrap();
        assert_eq!(raw.as_bytes(), doc.bytes().unwrap());
        if n % 9 == 0 {
            v = w.plan_vector(history(&v, "undo")).unwrap();
            v.change.apply(&mut raw).unwrap();
            assert_eq!(raw, before);
            v = w.plan_vector(history(&v, "redo")).unwrap();
            v.change.apply(&mut raw).unwrap();
        }
    }
    assert_ne!(raw, original);
    drop(w);
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let r = w.plan_vector(Request::Open { map: v.map }).unwrap();
    assert_eq!(r.change.text, raw);
    assert!(w
        .plan_vector(move_plan(&r, "present", "b", [0., 0.]))
        .is_err());
    assert!(w
        .plan_vector(move_plan(&r, "present", "b", [f64::NAN, 0.]))
        .is_err());
    assert_eq!(
        w.plan_vector(Request::Open { map: r.map })
            .unwrap()
            .change
            .text,
        raw
    );
}

#[test]
fn stale_vertex_receipts_cannot_overwrite_external_edits() {
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let v = w.plan_vector(Request::Practice).unwrap();
    let p = w
        .plan_vector(move_plan(&v, "present", "b", [52., 1.]))
        .unwrap();
    let path = home.path().join(format!("world/atlas/maps/{}.json", v.map));
    let mut other = MapV2::parse(v.change.text.as_bytes()).unwrap();
    other.title = "Different author".into();
    let external = other.bytes().unwrap();
    std::fs::write(&path, &external).unwrap();
    assert!(w.plan_vector(Request::Apply { receipt: p.token }).is_err());
    let open = w.plan_vector(Request::Open { map: v.map }).unwrap();
    assert!(!open.dirty);
    assert_eq!(open.change.text.as_bytes(), external);
    other.eras[0].layers.values_mut().next().unwrap().locked = true;
    std::fs::write(&path, other.bytes().unwrap()).unwrap();
    let open = w.plan_vector(Request::Open { map: open.map }).unwrap();
    assert!(w
        .plan_vector(move_plan(&open, "present", "b", [51., 1.]))
        .is_err());
}
#[test]
fn checked_application_svg_files_and_approximation_notice() {
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let v = w.plan_vector(Request::Practice).unwrap();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let import = |w: &mut Workspaces, file: &str| {
        w.vector_file(&v.map, &v.token, "present", "svg", &dir.join(file))
    };
    let source = include_str!("fixtures/inkscape-plain.svg");
    assert!(exchange::import(&sample(), "present", source).is_err());
    assert!(import(&mut w, "graphviz.svg").unwrap_err().contains("DTD"));
    let draft = import(&mut w, "inkscape-plain.svg").unwrap();
    assert!(draft.notice.contains("approximate"));
    let mut raw = v.change.text;
    draft.change.apply(&mut raw).unwrap();
    let d = MapV2::parse(raw.as_bytes()).unwrap();
    let e = &d.eras[0];
    let coast = &e.items[&draft.created[0]];
    assert_eq!(coast.name, "Coast");
    assert_eq!(coast.opacity, 0.75);
    let contours = paths(e, coast);
    assert_eq!(contours[0].knots[0].p, [4.2, 3.2]);
    assert!(contours[0].knots[0].outgoing.is_some());
    let oval = paths(e, &e.items[&draft.created[1]]);
    assert_eq!(oval[0].knots.len(), 4);
    assert!(oval[0].closed);
    for body in [
        r#"<text>&#x202e;Port</text>"#,
        r#"<path stroke-miterlimit="7" d="M0 0L1 2"/>"#,
        r#"<clipPath/>"#,
        r#"<pattern/>"#,
        r#"<path d="M1 1L2 2"><title><script/></title></path>"#,
    ] {
        let x = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50">{body}</svg>"#
        );
        assert!(exchange::import(&sample(), "present", &x).is_err());
    }
}
#[test]
fn refit_matches_rebuild_for_displaced_road_and_shared_edge() {
    for (mut doc, id, point) in [
        (road_map(200), "0000000000000001", [10000., 3000.]),
        (sample(), "b", [51., 1.]),
    ] {
        let mut tree = Index::new(&doc.eras[0]).unwrap();
        let e = &mut doc.eras[0];
        let before = e.vertices.insert(id.into(), point).unwrap();
        let owners = e
            .items
            .iter()
            .filter(|(_, i)| i.shape().is_some_and(|s| s.vertices().any(|v| v == id)))
            .map(|(k, _)| k.clone())
            .collect();
        let d = VertexDelta {
            era: e.id.clone(),
            id: id.into(),
            before,
            after: point,
            owners,
        };
        tree.refit_vertex(e, &d);
        let expected = Index::new(e).unwrap();
        let query = |idx: &Index, b| {
            idx.query(b)
                .into_iter()
                .map(|r| (r.id.clone(), r.bounds))
                .collect::<Vec<_>>()
        };
        for i in 0..500 {
            let x = f64::from(i * 19);
            let b = [x, 0., x + 30., 5000.];
            assert_eq!(query(&tree, b), query(&expected, b))
        }
    }
}
#[test]
fn moved_sample_marker_survives_rename_and_switch_invalidates_preview() {
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    w.open_sample(true).unwrap();
    let map = "a0000000000000000000000000000002";
    let token = w.atlas_open(map).unwrap().token;
    let v = w
        .plan_vector(Request::Upgrade {
            map: map.into(),
            expected: token,
        })
        .unwrap();
    let stable = "0000000000000000000000000000000c";
    let old = w.atlas_article_slug(stable).unwrap();
    let a = w.article(&old).unwrap();
    w.rename_article(&old, "renamed-lock", a.body).unwrap();
    let p = w
        .plan_vector(move_plan(&v, "present", "v-3", [212., 118.]))
        .unwrap();
    let v = w.plan_vector(Request::Apply { receipt: p.token }).unwrap();
    let v = w.plan_vector(history(&v, "save")).unwrap();
    assert_eq!(w.atlas_article_slug(stable).unwrap(), "renamed-lock");
    let target = w.atlas_targets(map).unwrap();
    assert_eq!(
        target.eras[0].features["new-lock"].article.as_deref(),
        Some(stable)
    );
    let p = w
        .plan_vector(move_plan(&v, "present", "v-3", [210., 118.]))
        .unwrap();
    w.leave_sample().unwrap();
    assert!(w.plan_vector(Request::Apply { receipt: p.token }).is_err());
    w.open_sample(false).unwrap();
    let recovered = w.plan_vector(Request::Open { map: map.into() }).unwrap();
    assert!(!recovered.dirty);
    let doc = MapV2::parse(recovered.change.text.as_bytes()).unwrap();
    assert_eq!(doc.eras[0].vertices["v-3"], [212., 118.]);
    assert!(w.chronology_open().is_ok());
}
#[test]
#[ignore = "release adversarial geometry profile"]
fn dense_border_and_overlap() {
    use std::time::Instant;
    let mut doc = sample();
    let e = &mut doc.eras[0];
    let mut border = vec!["b".to_owned()];
    for n in 1..1500 {
        let id = format!("edge{n}");
        e.vertices.insert(
            id.clone(),
            [49. + f64::from(n % 2) * 2., 50. * f64::from(n) / 1500.],
        );
        border.push(id);
    }
    border.push("c".into());
    for (name, extra, reverse) in [("west", ["d", "a"], false), ("east", ["e", "f"], true)] {
        let mut outer = border.clone();
        if reverse {
            outer.reverse()
        }
        outer.extend(extra.map(String::from));
        e.items.get_mut(name).unwrap().geometry =
            Geometry::Geo(Shape::Territory(vec![loreforge_core::atlas::Part {
                outer,
                holes: vec![],
            }]));
    }
    doc.validate().unwrap();
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let dir = home.path().join("world/atlas/maps");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{}.json", doc.id)), doc.bytes().unwrap()).unwrap();
    let mut v = w.plan_vector(Request::Open { map: doc.id }).unwrap();
    let mut times = vec![];
    for i in 0..100 {
        let t = Instant::now();
        let p = w
            .plan_vector(move_plan(
                &v,
                "present",
                "edge750",
                [49.5 + f64::from(i % 2), 25.],
            ))
            .unwrap();
        assert_eq!(p.vertex.unwrap().owners.len(), 2);
        v = w.plan_vector(Request::Apply { receipt: p.token }).unwrap();
        times.push(t.elapsed());
    }
    times.sort_unstable();
    println!(
        "1500 shared edges p50 {:?} p95 {:?} p99 {:?} max {:?}",
        times[49], times[94], times[98], times[99]
    );
    let mut roads = road_map(10000);
    for pt in roads.eras[0].vertices.values_mut() {
        pt[0] %= 80.;
        pt[1] %= 100.;
    }
    roads.validate().unwrap();
    let index = Index::new(&roads.eras[0]).unwrap();
    let t = Instant::now();
    let n = index
        .query([0., 0., 1., 1.])
        .into_iter()
        .filter(|row| scene::hit(&roads.eras[0], &row.id, [0., 0.], 1.))
        .count();
    assert_eq!(n, 10000);
    println!("10k overlapping line hits {:?}", t.elapsed());
    let e = &mut roads.eras[0];
    let template = e.items.values().next().unwrap().clone();
    for i in 10000..100000 {
        e.items.insert(format!("{i:032x}"), template.clone());
    }
    assert!(roads.validate().unwrap_err().contains("capacity"));
}
#[test]
fn exact_disk_comparison_catches_same_size_change_in_large_map() {
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let doc = road_map(1000);
    let dir = home.path().join("world/atlas/maps");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{}.json", doc.id));
    let mut bytes = doc.bytes().unwrap();
    assert!(bytes.len() > 1024 * 1024);
    std::fs::write(&file, &bytes).unwrap();
    let v = w.plan_vector(Request::Open { map: doc.id }).unwrap();
    let p = w
        .plan_vector(move_plan(&v, "present", "0000000000000001", [5., 5.]))
        .unwrap();
    let v = w.plan_vector(Request::Apply { receipt: p.token }).unwrap();
    let p = w
        .plan_vector(move_plan(&v, "present", "0000000000000001", [6., 6.]))
        .unwrap();
    *bytes.last_mut().unwrap() = b' ';
    std::fs::write(&file, &bytes).unwrap();
    assert!(w.plan_vector(Request::Apply { receipt: p.token }).is_err());
    let r = w.plan_vector(Request::Open { map: v.map }).unwrap();
    assert!(r.dirty && r.conflict);
    assert_eq!(
        MapV2::parse(r.change.text.as_bytes()).unwrap().eras[0].vertices["0000000000000001"],
        [5., 5.]
    );
    assert_eq!(std::fs::read(file).unwrap(), bytes);
}

#[test]
fn path_edits_enforce_extent_without_breaking_legacy_files() {
    let mut path = Contour::line(vec![[10., 10.], [40., 20.]], false);
    path.knots[0].outgoing = Some([95., 25.]);
    let create = |c| Command::Create {
        layer: "base".into(),
        name: "Edge".into(),
        ink: Ink::default(),
        art: Art::Path {
            contours: vec![c],
            rule: "evenodd".into(),
        },
    };
    let (doc, ids) = sample().apply("present", create(path.clone())).unwrap();
    let original = doc.bytes().unwrap();
    let mut invalid = path;
    invalid.knots[0].outgoing = Some([101., 25.]);
    for cmd in [
        create(invalid.clone()),
        Command::Path {
            item: ids[0].clone(),
            contours: vec![invalid.clone()],
        },
        // Both anchors remain inside, only the cubic control crosses the edge.
        Command::Transform {
            items: ids.clone(),
            matrix: transform([0.; 2], [6., 0.], 0., [1.; 2]),
            detach: false,
        },
    ] {
        assert!(doc
            .apply("present", cmd)
            .unwrap_err()
            .contains("outside map"));
        assert_eq!(doc.bytes().unwrap(), original);
    }
    let mut legacy = doc;
    let item = legacy.eras[0].items.get_mut(&ids[0]).unwrap();
    let Geometry::Art(Art::Path { contours, .. }) = &mut item.geometry else {
        panic!()
    };
    contours[0] = invalid;
    assert_eq!(MapV2::parse(&legacy.bytes().unwrap()).unwrap(), legacy);
}

#[test]
fn delete_vector_preserves_drafts_sketches_and_other_maps() {
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let keep = w.plan_vector(Request::Practice).unwrap();
    let blank = w
        .plan_vector(Request::New {
            title: "Disposable".into(),
            extent: Raster {
                width: 100,
                height: 100,
            },
        })
        .unwrap();
    let drawn = w.plan_vector(draw(&blank)).unwrap();
    assert!(w.atlas_delete(&blank.map, &blank.token).is_err());
    assert!(w.atlas_delete(&blank.map, &drawn.token).is_err());
    let saved = w.plan_vector(history(&drawn, "save")).unwrap();
    let sketch = w
        .vector_sketch(
            &saved.map,
            "other-era",
            SketchAction::Replace {
                previous: None,
                data: SketchData {
                    origin: saved.token.clone(),
                    tool: "Pen".into(),
                    layer: "places".into(),
                    name: "Unfinished".into(),
                    knots: vec![Knot::corner([1., 2.])],
                },
            },
        )
        .unwrap();
    assert!(w.atlas_delete(&saved.map, &saved.token).is_err());
    w.vector_sketch(
        &saved.map,
        "other-era",
        SketchAction::Clear {
            previous: sketch.digest.unwrap(),
        },
    )
    .unwrap();
    // A previously staged proposal must not be able to resurrect a removed map.
    let plan = w
        .plan_vector(Request::Plan {
            map: saved.map.clone(),
            era: "present".into(),
            expected: saved.token.clone(),
            command: Box::new(Command::Remove {
                items: drawn.created,
            }),
        })
        .unwrap();
    w.atlas_delete(&saved.map, &saved.token).unwrap();
    assert!(w
        .plan_vector(Request::Apply {
            receipt: plan.token,
        })
        .is_err());
    assert!(w
        .plan_vector(Request::Open {
            map: saved.map.clone(),
        })
        .is_err());
    drop(w);
    let (w, _) = Workspaces::open(home.path()).unwrap();
    assert_eq!(
        w.atlas_maps()
            .unwrap()
            .into_iter()
            .map(|m| m.id)
            .collect::<Vec<_>>(),
        vec![keep.map.clone()]
    );
    assert_eq!(
        w.vector(Request::Open { map: keep.map })
            .unwrap()
            .change
            .text,
        keep.change.text
    );
}

#[test]
fn vector_delete_respects_pending_and_saved_chronology() {
    use loreforge_core::chronology::{
        AtlasTarget, ChronologyAction, ChronologyEdit, Collection, HistoricalState,
    };
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let map = w.plan_vector(Request::Practice).unwrap();
    let timeline = w.chronology_open().unwrap();
    let state = HistoricalState {
        id: "ownership".into(),
        target: AtlasTarget::Layer {
            map: map.map.clone(),
            era: "present".into(),
            layer: "base".into(),
        },
        axis: "world".into(),
        from: None,
        until: None,
        name: "Harbors".into(),
        owner: "Council".into(),
        condition: String::new(),
        events: Vec::new(),
    };
    let pending = w
        .chronology_edit(
            &timeline.token,
            ChronologyEdit::Geography {
                state: Box::new(state),
            },
        )
        .unwrap();
    assert!(w.atlas_delete(&map.map, &map.token).is_err());
    let saved = w
        .chronology_action(&pending.token, ChronologyAction::Save)
        .unwrap();
    assert!(w.atlas_delete(&map.map, &map.token).is_err());
    let pending = w
        .chronology_edit(
            &saved.token,
            ChronologyEdit::Remove {
                collection: Collection::Geography,
                id: "ownership".into(),
            },
        )
        .unwrap();
    assert!(w.atlas_delete(&map.map, &map.token).is_err());
    w.chronology_action(&pending.token, ChronologyAction::Save)
        .unwrap();
    w.atlas_delete(&map.map, &map.token).unwrap();
    assert!(w.atlas_maps().unwrap().is_empty());
}

#[test]
fn vector_delete_after_interrupted_save_does_not_resurrect_map() {
    let home = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(home.path()).unwrap();
    let blank = w
        .plan_vector(Request::New {
            title: "Disposable".into(),
            extent: Raster {
                width: 100,
                height: 100,
            },
        })
        .unwrap();
    let drawn = w.plan_vector(draw(&blank)).unwrap();
    let mut raw = blank.change.text;
    drawn.change.apply(&mut raw).unwrap();
    std::fs::write(
        home.path()
            .join(format!("world/atlas/maps/{}.json", blank.map)),
        &raw,
    )
    .unwrap();
    let reconciled = w
        .plan_vector(Request::Open {
            map: blank.map.clone(),
        })
        .unwrap();
    assert!(!reconciled.dirty);
    w.atlas_delete(&blank.map, &reconciled.token).unwrap();
    drop(w);
    let (w, _) = Workspaces::open(home.path()).unwrap();
    assert!(w.atlas_maps().unwrap().is_empty());
    assert!(w.vector(Request::Open { map: blank.map }).is_err());
}
