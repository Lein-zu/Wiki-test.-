//! Embedded, offline practice workspace. Only freshly allocated roots are written.
use std::{
    fs::{self, File},
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

use crate::{
    atlas::{
        stable_id,
        storage::{build_asset, new_id, parse_map, read, subdir, Atlas},
    },
    chronology::storage::ChronologyStore,
    metadata,
    store::{directory_handle, error, write_atomic, Store},
};

macro_rules! fixture {
    ($file:expr) => {
        include_bytes!(concat!("../fixtures/sere-basin/", $file))
    };
}

macro_rules! articles {
    ($($slug:literal),* $(,)?) => {
        &[$(($slug, fixture!(concat!("articles/", $slug, ".md")))),*]
    };
}

const ARTICLES: &[(&str, &[u8])] = articles![
    "accord-talks",
    "amber-quay",
    "basin-office",
    "bell-calendar",
    "blind-pool",
    "charter-calendar",
    "dry-channel-account",
    "dry-channel-closure",
    "fenward",
    "glassbreak",
    "high-steps",
    "ida-vale",
    "ilo-renn",
    "keeper-house",
    "keepers-of-the-wick",
    "lantern-route",
    "lantern-vigil",
    "linn-weir",
    "lower-reeds",
    "mire-ferry",
    "new-lock",
    "old-weir-register",
    "old-weir",
    "open-ledger",
    "open-water",
    "osra-pell",
    "reed-compact",
    "salt-store",
    "sere-basin",
    "sluice-assembly",
    "span-guild",
    "start-here",
    "survey-season",
    "twin-bank-accord",
    "upland-road",
    "vesper-league",
    "vessa-oll",
];

macro_rules! map {
    ($id:literal) => {
        MapFile {
            id: $id,
            json: fixture!(concat!("maps/", $id, ".json")),
            png: fixture!(concat!("maps/", $id, ".png")),
        }
    };
}

struct MapFile {
    id: &'static str,
    json: &'static [u8],
    png: &'static [u8],
}

const MAPS: &[MapFile] = &[
    map!("a0000000000000000000000000000001"),
    map!("a0000000000000000000000000000002"),
];

pub(crate) fn copies(data: &Path) -> PathBuf {
    data.join("sample-copies")
}

pub(crate) fn open(data: &Path, reset: bool) -> Result<Store, String> {
    let pointer = data.join("sample-current");
    let parent = subdir(data, "sample-copies", true)?.ok_or("Missing sample directory.")?;
    if !reset {
        if let Some(bytes) = read(&pointer, 32)? {
            let id = std::str::from_utf8(&bytes).map_err(error)?;
            if !stable_id(id) {
                return Err("The sample selection is invalid. Use Reset sample workspace.".into());
            }
            let root = parent.path.join(id);
            directory_handle(&root)?;
            parent.verify()?;
            let mut store = Store::open(root)?;
            store.refresh()?;
            return Ok(store);
        }
    }

    // A distinct root also gives each copy independent Atlas and Timeline journals.
    // Neither reset nor failure traverses an existing copy or deletes any files.
    let id = new_id();
    let root = copies(data).join(&id);
    parent.verify()?;
    fs::create_dir(&root).map_err(error)?;
    let identity = directory_handle(&root)?;
    let mut store = Store::open(root.clone())?;
    install(&root)?;
    store.refresh()?;
    store.validate_articles()?;
    store.metadata_registry()?;
    Atlas {
        store: &store,
        data,
    }
    .validate_tree(true)?;
    ChronologyStore {
        store: &store,
        data,
    }
    .validate_clean()?;
    write_atomic(&pointer, id.as_bytes(), false, || {
        parent.verify()?;
        if directory_handle(&root)? != identity {
            return Err("The sample directory changed during installation.".into());
        }
        Ok(())
    })?;
    Ok(store)
}

fn install(root: &Path) -> Result<(), String> {
    let articles = root.join("articles");
    let maps = root.join("atlas/maps");
    let assets = root.join("atlas/assets");
    fs::create_dir(&articles).map_err(error)?;
    fs::create_dir_all(&maps).map_err(error)?;
    fs::create_dir(&assets).map_err(error)?;

    for (slug, body) in ARTICLES {
        write_new(&articles.join(format!("{slug}.md")), body)?;
    }
    write_new(
        &root.join(metadata::FILE),
        fixture!("metadata.loreforge.json"),
    )?;
    write_new(
        &root.join(crate::chronology::storage::FILE),
        fixture!("chronology.loreforge.json"),
    )?;
    for source in MAPS {
        let map = parse_map(source.json, source.id)?;
        let asset = assets.join(&map.asset);
        fs::create_dir(&asset).map_err(error)?;
        if build_asset(Cursor::new(source.png), &asset)? != map.raster {
            return Err(format!(
                "Sample raster dimensions differ for {}.",
                map.title
            ));
        }
        write_new(&maps.join(format!("{}.json", source.id)), source.json)?;
    }
    Ok(())
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = File::create_new(path).map_err(error)?;
    file.write_all(bytes).map_err(error)?;
    file.sync_all().map_err(error)
}
