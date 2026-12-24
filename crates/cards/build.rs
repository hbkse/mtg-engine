//! Combines the card store's shards (`sets/<code>/`, one crate per home
//! set): writes `OUT_DIR/shards.rs`, `SHARDS`, every shard's `DEFS` behind
//! its `set-<code>` feature. Reads no card data, so a card edit reruns it
//! in milliseconds.
//!
//! The build fails if a shard isn't in this crate's manifest (its
//! dependency, its feature and its place in `default`) or the workspace's
//! (its release profile; `cargo run -q -p mtg-engine-card-build -- sync`
//! writes them all), if two shards have a file
//! for the same card, or if a card is in more than one of the store, the
//! blocked list (`src/blocked.rs`) and the excluded list
//! (`src/excluded.rs`).

use mtg_engine_card_build::{manifest_dir, repo_root, rust_files, store, write};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

fn main() {
    let krate = manifest_dir();
    let root = repo_root(&krate);
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=src/blocked.rs");
    println!("cargo:rerun-if-changed=src/excluded.rs");
    println!("cargo:rerun-if-changed=sets");
    let codes = store::shards(&root);
    let manifest = std::fs::read_to_string(krate.join("Cargo.toml")).unwrap();
    let workspace = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    println!("cargo:rerun-if-changed=../../Cargo.toml");
    let lists = store::listed(&manifest).into_iter().zip([
        "`default` in crates/cards/Cargo.toml",
        "the features of crates/cards/Cargo.toml",
        "the dependencies of crates/cards/Cargo.toml",
    ]);
    let profiles = store::listed(&workspace)
        .into_iter()
        .zip(["the release profiles of the root Cargo.toml"]);
    for (list, what) in lists.chain(profiles) {
        for code in &codes {
            if !list.contains(code) {
                panic!(
                    "crates/cards/sets/{code} isn't in {what}: \
                     `cargo run -q -p mtg-engine-card-build -- sync` lists every shard"
                );
            }
        }
    }
    // Every card in the store, by constant: its shard.
    let mut store: BTreeMap<String, String> = BTreeMap::new();
    for code in &codes {
        for stem in rust_files(&krate.join("sets").join(code).join("src/defs")) {
            if let Some(other) = store.insert(stem.to_ascii_uppercase(), code.clone()) {
                panic!(
                    "{stem}.rs is in both crates/cards/sets/{other} and crates/cards/sets/{code}: \
                     a card has one file"
                );
            }
        }
    }
    let blocked = listed_cards(&krate.join("src/blocked.rs"));
    let excluded = listed_cards(&krate.join("src/excluded.rs"));
    for card in &blocked {
        if let Some(code) = store.get(card) {
            panic!("{card} is in the card store (crates/cards/sets/{code}) and blocked");
        }
        if excluded.contains(card) {
            panic!("{card} is blocked and excluded");
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for card in &excluded {
        if let Some(code) = store.get(card) {
            panic!("{card} is in the card store (crates/cards/sets/{code}) and excluded");
        }
        if !seen.insert(card) {
            panic!("src/excluded.rs: {card} is listed twice");
        }
    }
    let mut out = String::from(
        "/// Every shard's cards (`DEFS`), for the shards this build has (features\n\
         /// `set-<code>`).\n\
         const SHARDS: &[&[(&str, CardBuilder)]] = &[\n",
    );
    for code in &codes {
        let _ = writeln!(
            out,
            "    #[cfg(feature = \"set-{code}\")]\n    mtg_engine_cards_{code}::DEFS,"
        );
    }
    out.push_str("];\n");
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    write(&out_dir.join("shards.rs"), &out);
}

/// The cards a status list names (the constants after each `card:`), in
/// listed order.
fn listed_cards(path: &Path) -> Vec<String> {
    let text: String = std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| match l.find("//") {
            Some(i) => &l[..i],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n");
    let Some(start) = text.find("= &[") else {
        panic!("{}: no `= &[` list", path.display());
    };
    let mut cards = vec![];
    let mut rest = &text[start..];
    while let Some(i) = rest.find("card:") {
        let before = rest[..i].chars().last();
        rest = rest[i + 5..].trim_start();
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let end = rest.find([',', '}', '\n']).unwrap_or(rest.len());
        cards.push(rest[..end].trim().trim_start_matches("ids::").to_string());
        rest = &rest[end..];
    }
    cards
}
