//! Saved data from earlier versions (`tests/compat/<version>/` at the repository root) must open in
//! the Rust core with exactly the projects, assets, versions, groups, covers and operation records the
//! former TypeScript (Electron) version recorded in `expected.json`, and opening must write nothing.
//! The samples are fixed records of data written by that version; they cannot be regenerated since
//! the TypeScript code was removed in 0.7.0.

use raw_core::{
    catalog, fs::sha256_hex, groups::Groups, operations::Operations, projects::CoverSource,
    projects::Projects, store::Store, versions::Versions,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn samples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/compat")
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// SHA-256 of every file, except SQLite's transient WAL and shared-memory files.
fn digest(dir: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            if path.is_dir() {
                walk(root, &path, out);
            } else if !name.ends_with(".sqlite-wal") && !name.ends_with(".sqlite-shm") {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, sha256_hex(&fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// The same summary as tests/support/compat-sample.ts, read through the public services.
fn summarize(data: &Path) -> Value {
    let store = Store::open(&data.join("catalog.sqlite")).unwrap();
    let versions = Versions::new(&store, data);
    let operations = Operations::new(&store, data);
    let groups = Groups::new(&store);
    let projects = Projects::new(&store, data);
    let mut list = catalog::projects(&store.conn).unwrap();
    list.sort_by(|a, b| a.id.cmp(&b.id));
    let mut out = Vec::new();
    for p in list {
        let encrypted = catalog::codec(&store.conn, &p.id)
            .unwrap()
            .and_then(|c| c.key)
            .is_some();
        let cover = projects.cover(&p.id).unwrap().map(|c| match c {
            CoverSource::Custom(bytes) => sha256_hex(&bytes),
            CoverSource::Asset(id) => sha256_hex(&versions.bytes(&id, None).unwrap()),
        });
        let mut group_list = groups.list(&p.id).unwrap();
        group_list.sort_by(|a, b| a.id.cmp(&b.id));
        let mut operation_list = operations.list(&p.id).unwrap();
        operation_list.sort_by(|a, b| a.id.cmp(&b.id));
        let assets: Vec<Value> = catalog::assets(&store.conn, &p.id)
            .unwrap()
            .into_iter()
            .map(|a| {
                let usable = a.error.is_none() && a.hash.is_some();
                let state = usable.then(|| versions.state(&a.id).unwrap());
                let original = usable.then(|| sha256_hex(&versions.bytes(&a.id, None).unwrap()));
                let version_list: Vec<Value> = state
                    .as_ref()
                    .map(|s| s.versions.clone())
                    .unwrap_or_default()
                    .into_iter()
                    .map(|v| {
                        let bytes = sha256_hex(&versions.bytes(&a.id, Some(&v.id)).unwrap());
                        json!({
                            "id": v.id, "number": v.number, "hash": v.hash, "width": v.width,
                            "height": v.height, "alpha": v.alpha, "name": v.name,
                            "created": v.created, "differences": v.differences, "bytes": bytes,
                        })
                    })
                    .collect();
                json!({
                    "id": a.id, "path": a.path, "hash": a.hash, "width": a.width, "height": a.height,
                    "alpha": a.alpha, "error": a.error, "original": original,
                    "active": state.as_ref().and_then(|s| s.active.clone()),
                    "deployed": state.as_ref().and_then(|s| s.deployed.clone()),
                    "versions": version_list,
                })
            })
            .collect();
        out.push(json!({
            "id": p.id, "name": p.name, "root": p.root, "engine": p.engine, "status": p.status,
            "created": p.created, "encrypted": encrypted, "cover": cover,
            "groups": group_list.iter().map(|g| json!({"id": g.id, "name": g.name, "assetIds": g.asset_ids})).collect::<Vec<_>>(),
            "operations": operation_list.iter().map(|o| json!({"id": o.id, "kind": o.kind, "status": o.status, "items": o.items.len()})).collect::<Vec<_>>(),
            "assets": assets,
        }));
    }
    json!({ "projects": out })
}

#[test]
fn saved_samples_open_unchanged() {
    let mut versions: Vec<_> = fs::read_dir(samples())
        .expect("tests/compat is missing")
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    assert!(!versions.is_empty(), "no saved sample");
    for sample in versions {
        let name = sample.file_name().unwrap().to_string_lossy().to_string();
        let dir =
            std::env::temp_dir().join(format!("raw-compat-rs-{name}-{}", uuid::Uuid::new_v4()));
        copy_dir(&sample.join("data"), &dir);
        let before = digest(&dir);
        let expected: Value =
            serde_json::from_str(&fs::read_to_string(sample.join("expected.json")).unwrap())
                .unwrap();
        let actual = summarize(&dir);
        let after = digest(&dir);
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(actual, expected, "summary of {name}");
        assert_eq!(after, before, "opening {name} must not rewrite it");
    }
}
