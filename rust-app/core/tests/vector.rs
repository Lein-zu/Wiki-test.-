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
