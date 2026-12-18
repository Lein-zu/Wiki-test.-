#![cfg(feature = "storage")]
use loreforge_core::{atlas, metadata, workspace::Workspaces};
use serde_json::json;
use std::{fs, path::Path, time::Instant};

fn timings(name: &str, mut f: impl FnMut()) {
    let mut times = Vec::new();
    for _ in 0..31 {
        let now = Instant::now();
        f();
        times.push(now.elapsed().as_micros());
    }
    times.sort_unstable();
    eprintln!("{name} p50={} p95={} us", times[15], times[29]);
}

fn exercise(n: usize, count: usize) {
    let data = tempfile::tempdir().unwrap();
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    let info = world.open_sample(false).unwrap();
    let root = Path::new(&info.path);
    let old = world.article("reed-compact").unwrap();
    let stable = atlas::article_id(&old.body).unwrap();
    let mut registry = serde_json::to_value(world.metadata_index().unwrap().registry).unwrap();
    for i in 0..300 {
        let tag = format!("ports/p{i}");
        registry["tags"][&tag] = json!({"path":tag,"color":"#704030"});
    }
    fs::write(
        root.join(metadata::FILE),
        serde_json::to_vec(&registry).unwrap(),
    )
    .unwrap();
    let generated = n - world.search("").unwrap().len();
    for i in 0..generated {
        let header = json!({"tags":[format!("ports/p{}",i%300),"geography"],"properties":{
            "authority":{"type":"article","value":format!("id:{stable}")},
            "depth":{"type":"quantity","value":{"amount":i,"unit":"rod"}},
            "boats":{"type":"number","value":i}}});
        let mut body=format!("<!-- loreforge-metadata\n{header}\n-->\n# Dock {i}\n\nLedger of [[Reed Compact]] and [[slug:reed-compact|wards]].\n\n");
        for k in 1..=10 {
            body.push_str(&format!(
                "Cargo transferred to [[dock-{}]] for inspection. ",
                (i + k) % generated
            ));
        }
        fs::write(root.join(format!("articles/dock-{i}.md")), body).unwrap();
    }
    let map_id = "a0000000000000000000000000000001";
    let mut map = world.atlas_open(map_id).unwrap().map;
    let era = &mut map.eras[0];
    let mut doc = world.chronology_open().unwrap().document;
    for i in 0..count {
        let mut dock = era.features["fenward"].clone();
        dock.article = Some(stable.into());
        dock.name = format!("Dock {i}");
        let vertex = format!("dock-{i}");
        let mut position = era.vertices["v-1"];
        position[0] += (i % 50) as f64;
        position[1] += (i / 50) as f64;
        era.vertices.insert(vertex.clone(), position);
        dock.shape = atlas::Shape::Marker(vertex.clone());
        era.features.insert(vertex.clone(), dock);
        let mut event = doc.events[0].clone();
        event.id = vertex;
        event.title = format!("Inspection {i}");
        event.articles = vec![stable.into()];
        doc.events.push(event);
    }
    fs::write(
        root.join(format!("atlas/maps/{map_id}.json")),
        serde_json::to_vec(&map).unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("chronology.loreforge.json"),
        serde_json::to_vec(&doc).unwrap(),
    )
    .unwrap();
    drop(world);
    let now = Instant::now();
    let (mut world, _) = Workspaces::open(data.path()).unwrap();
    world.open_sample(false).unwrap();
    eprintln!("{n} articles: open + index {:?}", now.elapsed());
    let ids = world.search("").unwrap();
    assert_eq!(ids.len(), n);
    let catalog = loreforge_core::links::Lookup::new(world.article_catalog().unwrap());
    let index = world.metadata_index().unwrap();
    assert_eq!(index.articles.len(), n);
    let filter = metadata::Filter {
        tags: ["geography".into(), "ports".into()].into(),
        property: "boats".into(),
        operator: "gt".into(),
        value: "10".into(),
        ..Default::default()
    };
    timings("filter", || {
        assert_eq!(
            metadata::filtered(&ids, &index, &filter).len(),
            generated - 11
        )
    });
    timings("FTS", || {
        assert_eq!(world.search("Cargo transferred").unwrap().len(), generated)
    });
    let matches = (0..generated)
        .filter(|i| i.to_string().starts_with("99"))
        .take(12)
        .count();
    timings("autocomplete", || {
        assert_eq!(catalog.suggestions("Dock 99").count(), matches)
    });
    timings("backlinks", || {
        assert!(world.backlinks("reed-compact").unwrap().len() >= generated)
    });
    timings("save", || {
        let mut a = world.article("dock-0").unwrap();
        let previous = a.body.clone();
        a.body.push('!');
        assert!(world
            .save(a, Some(previous))
            .unwrap()
            .index_warning
            .is_none());
    });
    let now = Instant::now();
    assert!(world
        .rename_article("reed-compact", "reed-union", old.body.clone())
        .unwrap()
        .index_warning
        .is_none());
    eprintln!("rename {:?}", now.elapsed());
    assert_eq!(world.atlas_article_slug(stable).unwrap(), "reed-union");
    let incoming = world.backlinks("reed-union").unwrap();
    assert_eq!(
        incoming.iter().filter(|id| id.starts_with("dock-")).count(),
        generated
    );
    assert_eq!(world.atlas_open(map_id).unwrap().map, map);
    assert_eq!(world.chronology_open().unwrap().document, doc);
    world.refresh().unwrap();
    assert_eq!(world.backlinks("reed-union").unwrap(), incoming);
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        eprintln!("{:?}", status.lines().find(|s| s.starts_with("VmHWM:")));
    }
}
#[test]
fn country_move_keeps_references() {
    exercise(350, 300)
}
#[test]
#[ignore = "release scale measurement"]
fn audit_scale() {
    for n in [1000, 10000] {
        exercise(n, 2000)
    }
}
