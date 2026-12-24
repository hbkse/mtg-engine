//! Writes the cards as data (`cards::export::files`: each implemented
//! card's definition, the index, the sets' manifests, the tokens and the
//! display data, and the language packs of this build (features
//! `lang-<tag>`); that module documents the files) into each directory
//! given, for tools. The wasm build embeds the same data (`wasm/build.rs`),
//! so the frontends don't need this.
//!
//! The output is deterministic (the same cards give the same bytes). Files
//! in the directory that are no longer written are removed.
//!
//! Usage: `cargo run --example export_cards -- <dir> [<dir> ...]`

use mtg_engine::cards;
use std::collections::BTreeMap;
use std::path::Path;

fn main() {
    let dirs: Vec<String> = std::env::args().skip(1).collect();
    if dirs.is_empty() {
        eprintln!("usage: export_cards <dir> [<dir> ...]");
        std::process::exit(2);
    }
    let mut files = cards::export::files();
    files.extend(cards::export::language_files());
    for dir in &dirs {
        write_dir(Path::new(dir), &files);
    }
    let raw: usize = files.values().map(String::len).sum();
    let count = |prefix: &str| files.keys().filter(|k| k.starts_with(prefix)).count();
    println!(
        "{} cards and {} sets in {} files, {} KB (index {} KB) to {}",
        count("defs/"),
        count("sets/"),
        files.len(),
        raw / 1024,
        files["index.json"].len() / 1024,
        dirs.join(", ")
    );
}

/// Writes `files` into `dir`, leaving a file with the same contents alone
/// and removing `.json` files (at any depth) that aren't in `files`.
fn write_dir(dir: &Path, files: &BTreeMap<String, String>) {
    std::fs::create_dir_all(dir).unwrap_or_else(|e| panic!("create {}: {e}", dir.display()));
    remove_stale(dir, dir, files);
    for (name, text) in files {
        let path = dir.join(name);
        if std::fs::read_to_string(&path).is_ok_and(|old| old == *text) {
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&path, text).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
    }
}

fn remove_stale(root: &Path, dir: &Path, files: &BTreeMap<String, String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            remove_stale(root, &path, files);
            continue;
        }
        let name = path
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if name.ends_with(".json") && !files.contains_key(&name) {
            std::fs::remove_file(&path).unwrap();
        }
    }
}
