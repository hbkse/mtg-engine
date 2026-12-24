//! What the card store's build scripts share, and the `card-store` tool's
//! logic: a build-dependency of every crate of the card store
//! (`crates/cards/README.md` has the layout).
//!
//! - [`data`]: reading the card data (`data/sets/`, `data/tokens/`, the set
//!   index `data/index.json`) into the tables the data crate generates, and
//!   each card's home set ([`data::home_sets`]);
//! - [`shard`]: the build script of a shard (one crate per home set,
//!   `crates/cards/sets/<code>/`): its card files, the constants they name
//!   and the `src/lib.rs` it generates;
//! - [`store`]: the shards as a whole: where a card's file goes, creating a
//!   shard, the aggregator's (`crates/cards/Cargo.toml`) list of shards.
//!
//! Built with optimizations even in dev builds (the workspace's
//! `[profile.dev.package]`), as it parses tens of megabytes of JSON when it
//! has to read the data.

use std::path::{Path, PathBuf};

pub mod data;
pub mod shard;
pub mod store;

/// The repository's root: the nearest directory above `dir` (or `dir`
/// itself) with `data/sets/`.
pub fn repo_root(dir: &Path) -> PathBuf {
    let mut at = dir.to_path_buf();
    loop {
        if at.join("data/sets").is_dir() {
            return at;
        }
        if !at.pop() {
            panic!("no data/sets/ above {}", dir.display());
        }
    }
}

/// The directory of the package being built (`CARGO_MANIFEST_DIR`).
pub fn manifest_dir() -> PathBuf {
    PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("run by cargo"))
}

/// Writes `contents` unless the file already has them (keeps its mtime, so
/// nothing downstream rebuilds for nothing).
pub fn write(path: &Path, contents: &str) {
    if std::fs::read_to_string(path).is_ok_and(|old| old == contents) {
        return;
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    }
    std::fs::write(path, contents).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

/// [`write`] for a file in the source tree that a build script both writes
/// and watches (`cargo:rerun-if-changed`, so that a checkout or a merge
/// changing it reruns the script): a new version gets an mtime from before
/// the script started (`started`), so cargo doesn't take the script's own
/// write for a change and rerun it (and rebuild the crate) next time.
pub fn write_generated(path: &Path, contents: &str, started: std::time::SystemTime) {
    if std::fs::read_to_string(path).is_ok_and(|old| old == contents) {
        return;
    }
    write(path, contents);
    let before = started - std::time::Duration::from_secs(1);
    let file = std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap_or_else(|e| panic!("open {}: {e}", path.display()));
    file.set_modified(before)
        .unwrap_or_else(|e| panic!("set the mtime of {}: {e}", path.display()));
}

/// The entries of `dir`, sorted; none if it doesn't exist.
pub fn sorted_entries(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return vec![];
    };
    let mut paths: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).collect();
    paths.sort();
    paths
}

/// The stems of the `.rs` files in `dir` (but `mod.rs`), sorted.
pub fn rust_files(dir: &Path) -> Vec<String> {
    sorted_entries(dir)
        .into_iter()
        .filter_map(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_suffix(".rs"))
                .filter(|stem| *stem != "mod")
                .map(str::to_string)
        })
        .collect()
}

/// The constant for a card name: its ASCII words in upper case joined by
/// `_` (accents dropped, apostrophes removed: Hero's Downfall ->
/// HEROS_DOWNFALL), with a leading `_` if it would start with a digit.
pub fn const_name(name: &str) -> String {
    let ascii: String = name.chars().filter_map(fold_to_ascii).collect();
    let ascii = ascii.replace('\'', "");
    let words: Vec<String> = ascii
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_uppercase)
        .collect();
    let ident = words.join("_");
    if ident.starts_with(|c: char| c.is_ascii_digit()) {
        format!("_{ident}")
    } else {
        ident
    }
}

/// A character of a card name as ASCII: a Latin letter loses its accent,
/// other non-ASCII punctuation and symbols are dropped (as keeping only the
/// ASCII of a compatibility decomposition would). A non-ASCII letter this
/// doesn't know stops the build, to be added here.
fn fold_to_ascii(c: char) -> Option<char> {
    const FROM: &str = "ÀÁÂÃÄÅÇÈÉÊËÌÍÎÏÑÒÓÔÕÖÙÚÛÜÝàáâãäåçèéêëìíîïñòóôõöùúûüýÿĀāĂăĄąĆćĈĉĊċČčĎďĒēĔĕĖėĘęĚěĜĝĞğĠġĢģĤĥĨĩĪīĬĭĮįİĴĵĶķĹĺĻļĽľĿŀŃńŅņŇňŌōŎŏŐőŔŕŖŗŘřŚśŜŝŞşŠšŢţŤťŨũŪūŬŭŮůŰűŲųŴŵŶŷŸŹźŻżŽžſ";
    const TO: &str = "AAAAAACEEEEIIIINOOOOOUUUUYaaaaaaceeeeiiiinooooouuuuyyAaAaAaCcCcCcCcDdEeEeEeEeEeGgGgGgGgHhIiIiIiIiIJjKkLlLlLlLlNnNnNnOoOoOoRrRrRrSsSsSsSsTtTtUuUuUuUuUuUuWwYyYZzZzZzs";
    if c.is_ascii() {
        return Some(c);
    }
    if let Some(i) = FROM.chars().position(|f| f == c) {
        return TO.chars().nth(i);
    }
    if c.is_alphanumeric() {
        panic!("card name character {c:?} has no ASCII folding; add it to crates/cards/build");
    }
    None
}

/// The file stem of a card's definition: its constant in lower case
/// ("Hero's Downfall" is `heros_downfall`, "Adventurous Eater // Have a
/// Bite" `adventurous_eater_have_a_bite`, "+2 Mace" `_2_mace`).
pub fn file_stem(constant: &str) -> String {
    constant.to_ascii_lowercase()
}

/// Rust's reserved words, which a module name escapes (`r#`).
const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// The module a file with this stem is (`r#` for a reserved word).
pub fn module_name(stem: &str) -> String {
    if KEYWORDS.contains(&stem) {
        format!("r#{stem}")
    } else {
        stem.to_string()
    }
}
