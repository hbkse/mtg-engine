//! `card-store`: placing cards in the card store's shards (one crate per
//! home set, `crates/cards/sets/<code>/`; `crates/cards/README.md`).
//!
//!     cargo run -q -p mtg-engine-card-build -- path <card name | set code>...
//!         where each card's file goes; for a set code, every card of that
//!         set in data/sets/ with no file in the store yet
//!     cargo run -q -p mtg-engine-card-build -- place <file.rs>...
//!         moves card files (written anywhere, named after their card) into
//!         their home set's shard, creating the shard if it's new
//!     cargo run -q -p mtg-engine-card-build -- shard <code>
//!         creates the shard of set <code>
//!     cargo run -q -p mtg-engine-card-build -- sync
//!         after a merge: rewrites the lists of shards (crates/cards/Cargo.toml,
//!         Cargo.toml) to the shards in crates/cards/sets/, and the files
//!         the shards' and the token store's builds generate, which the merge
//!         leaves out of order, without building any of them
//!     cargo run -q -p mtg-engine-card-build -- rename-tokens <commit>
//!         after token data was fetched or merged: a token's constant changes
//!         when another token now shares its name, so the token files and
//!         every use follow from the constants <commit> had to today's
//!         (after a merge, once for each parent)

use mtg_engine_card_build::data::token_tables;
use mtg_engine_card_build::shard::{self, Data};
use mtg_engine_card_build::{
    const_name, module_name, repo_root, rust_files, store, write_generated,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = repo_root(&std::env::current_dir().unwrap());
    let mut data = Data::new(&root);
    match args.first().map(String::as_str) {
        Some("path") => path(&mut data, &args[1..]),
        Some("place") => place(&mut data, &args[1..]),
        Some("shard") => {
            for code in &args[1..] {
                if store::create_shard(&mut data, code) {
                    println!("created crates/cards/sets/{code}");
                }
            }
        }
        Some("sync") => {
            store::sync(&root);
            generate(&mut data);
        }
        Some("rename-tokens") if args.len() == 2 => rename_tokens(&root, &args[1]),
        _ => {
            eprintln!(
                "usage: card-store path <card name | set code>... | place <file.rs>... | shard <code> | sync | rename-tokens <commit>"
            );
            std::process::exit(2);
        }
    }
}

/// Rewrites each shard's `src/lib.rs` and the token store's module list from
/// the files there are, as their build scripts would.
fn generate(data: &mut Data) {
    let started = std::time::SystemTime::now();
    let root = data.root().to_path_buf();
    for code in store::shards(&root) {
        shard::generate(&shard::dir(&root, &code), data, started);
    }
    let defs = root.join("crates/cards/tokens/src/defs");
    let list = defs.join("mod.rs");
    let old = std::fs::read_to_string(&list).unwrap();
    let mut new: String = old
        .lines()
        .take_while(|line| !line.starts_with("pub(crate) mod "))
        .flat_map(|line| [line, "\n"])
        .collect();
    for stem in rust_files(&defs) {
        new += &format!("pub(crate) mod {};\n", module_name(&stem));
    }
    write_generated(&list, &new, started);
}

/// Moves the token files and rewrites the uses of the tokens whose constant
/// isn't the one `commit`'s token data gave them.
fn rename_tokens(root: &Path, commit: &str) {
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    let old_dir = std::env::temp_dir().join(format!("card-store-tokens-{}", std::process::id()));
    std::fs::create_dir_all(&old_dir).unwrap();
    for file in git(&["ls-tree", "--name-only", commit, "data/tokens/"]).lines() {
        let to = old_dir.join(Path::new(file).file_name().unwrap());
        std::fs::write(to, git(&["show", &format!("{commit}:{file}")])).unwrap();
    }
    let old = token_tables(&old_dir).names;
    std::fs::remove_dir_all(&old_dir).unwrap();
    let new = token_tables(&root.join("data/tokens")).names;
    let renamed: BTreeMap<String, String> = old
        .into_iter()
        .filter_map(|(oid, from)| {
            let to = new.get(&oid)?;
            (*to != from).then(|| (from, to.clone()))
        })
        .collect();

    // Every file is read before any is written, in case two trade names.
    let defs = root.join("crates/cards/tokens/src/defs");
    let mut moved = vec![];
    for (from, to) in &renamed {
        let file = defs.join(format!("{}.rs", from.to_ascii_lowercase()));
        if let Ok(text) = std::fs::read_to_string(&file) {
            std::fs::remove_file(&file).unwrap();
            moved.push((defs.join(format!("{}.rs", to.to_ascii_lowercase())), text));
        }
        println!("{from} -> {to}");
    }
    for (file, text) in moved {
        std::fs::write(file, text).unwrap();
    }
    for file in git(&["ls-files", "-co", "--exclude-standard", "*.rs"]).lines() {
        let path = root.join(file);
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let changed = rename_uses(&text, &renamed);
        if changed != text {
            std::fs::write(&path, changed).unwrap();
        }
    }
}

/// `text` with each `token_ids::OLD` under its new name, and `OLD` alone
/// where a `use` brings it in.
fn rename_uses(text: &str, renamed: &BTreeMap<String, String>) -> String {
    const PATH: &str = "token_ids::";
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let words =
        |s: &str| -> BTreeSet<String> { s.split(|c| !is_word(c)).map(str::to_string).collect() };
    let imported: BTreeSet<String> = text
        .split(';')
        .filter_map(|item| item.rsplit_once("use ")?.1.split_once(PATH))
        .flat_map(|(_, names)| words(names))
        .collect();
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(is_word) {
        out += &rest[..start];
        rest = &rest[start..];
        let end = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
        let word = &rest[..end];
        let ours = out.ends_with(PATH) || imported.contains(word);
        out += renamed
            .get(word)
            .filter(|_| ours)
            .map_or(word, String::as_str);
        rest = &rest[end..];
    }
    out + rest
}

/// Every card file in the store: constant -> shard code.
fn store_files(root: &Path) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    for code in store::shards(root) {
        for stem in rust_files(&shard::dir(root, &code).join("src/defs")) {
            files.insert(stem.to_ascii_uppercase(), code.clone());
        }
    }
    files
}

fn path(data: &mut Data, args: &[String]) {
    let root = data.root().to_path_buf();
    let store = store_files(&root);
    let homes = data.homes().clone();
    let tables = data.tables();
    for arg in args {
        let cards: Vec<(String, String)> = if let Some(set) =
            tables.sets.iter().find(|s| s.code == *arg)
        {
            let mut seen = BTreeSet::new();
            set.entries
                .iter()
                .filter(|(_, constant, _)| !store.contains_key(constant))
                .filter(|(_, constant, _)| seen.insert(constant.clone()))
                .map(|(_, constant, oid)| (constant.clone(), oid.clone()))
                .collect()
        } else {
            let constant = const_name(arg);
            match tables.constants.get(&constant) {
                Some(oid) => vec![(constant, oid.clone())],
                None => {
                    eprintln!("{arg}: no card in data/sets/ has this name, and no set this code");
                    continue;
                }
            }
        };
        for (constant, oid) in cards {
            let file = match store.get(&constant) {
                Some(code) => shard::card_file(&root, code, &constant),
                None => shard::card_file(&root, &homes[&oid], &constant),
            };
            let name = &tables.cards[&oid].1["name"];
            let file = file
                .strip_prefix(&root)
                .unwrap_or(&file)
                .display()
                .to_string();
            println!("{}\t{file}", name.as_str().unwrap_or_default());
        }
    }
}

fn place(data: &mut Data, files: &[String]) {
    let root = data.root().to_path_buf();
    let store = store_files(&root);
    let homes = data.homes().clone();
    let mut touched: BTreeSet<PathBuf> = BTreeSet::new();
    for file in files {
        let from = std::fs::canonicalize(file).unwrap_or_else(|e| panic!("{file}: {e}"));
        let stem = from.file_stem().unwrap().to_str().unwrap().to_string();
        let constant = stem.to_ascii_uppercase();
        let Some(oid) = data.card(&constant) else {
            eprintln!("{file}: no card in data/sets/ has this file name (left where it is)");
            continue;
        };
        let home = homes[&oid].clone();
        if let Some(code) = store.get(&constant)
            && shard::card_file(&root, code, &constant) != from
        {
            eprintln!("{file}: the store has this card already, in crates/cards/sets/{code}");
            continue;
        }
        if store::create_shard(data, &home) {
            println!("created crates/cards/sets/{home}");
        }
        let to = shard::card_file(&root, &home, &constant);
        if to == from {
            continue;
        }
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::rename(&from, &to).unwrap_or_else(|e| panic!("move {file}: {e}"));
        println!("{} -> {}", file, to.strip_prefix(&root).unwrap().display());
        touched.insert(shard::dir(&root, &home));
        if let Ok(rest) = from.strip_prefix(root.join("crates/cards/sets"))
            && let Some(code) = rest.iter().next()
        {
            touched.insert(shard::dir(&root, code.to_str().unwrap()));
        }
    }
    for dir in touched {
        shard::generate(&dir, data, std::time::SystemTime::now());
    }
}
