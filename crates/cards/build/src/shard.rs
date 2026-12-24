//! A shard of the card store: the crate of the cards whose home set is one
//! set (`crates/cards/sets/<code>/`, package `mtg-engine-cards-<code>`),
//! one file per card in `src/defs/<name>.rs`.
//!
//! Its build script ([`build`]) writes the shard's `src/lib.rs` (committed,
//! never edited by hand): the `mod` declarations of its card files (so
//! that rustfmt reaches them), `DEFS` (each card's oracle id and `card`
//! function, which the aggregator `mtg-engine-cards` combines into the
//! registry's compiled cards), and the constants its files name, `ids`
//! (`crate::ids::X`: the shard's own cards and any other card a file names,
//! such as a meld partner) and `token_ids` (`crate::token_ids::X`: the
//! tokens its files make). Those constants are kept in `lib.rs` once
//! written: a build reads the card data only for a constant a file names
//! for the first time (or a card file that is new to the shard), so editing
//! a card, or fetching data, never makes a shard read the data, and no
//! shard depends on a table that changes when another set is fetched.
//!
//! A card file new to the shard (not yet in `lib.rs`) must be a card in
//! `data/sets/` whose home set ([`crate::data::home_sets`]) is the shard's:
//! the build fails otherwise, naming the shard the file goes in. A file
//! already in `lib.rs` is never checked against the rule again (where a
//! card's file was placed is the committed fact; a later set index that
//! would give the card another home set doesn't move it).
//!
//! `tests/cards/card_data.rs` checks every shard's constants against the
//! data's (`cards::constants`).

use crate::data::{SetIndex, Tables, TokenTables, card_tables, home_sets, set_index, token_tables};
use crate::{file_stem, module_name, repo_root, rust_files, write_generated};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The card data, read when first needed.
pub struct Data {
    root: PathBuf,
    tables: Option<Tables>,
    tokens: Option<TokenTables>,
    index: Option<SetIndex>,
    homes: Option<BTreeMap<String, String>>,
}

impl Data {
    /// The data of the repository at `root`, nothing read yet.
    pub fn new(root: &Path) -> Data {
        Data {
            root: root.to_path_buf(),
            tables: None,
            tokens: None,
            index: None,
            homes: None,
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The cards (`data/sets/`).
    pub fn tables(&mut self) -> &Tables {
        let root = &self.root;
        self.tables
            .get_or_insert_with(|| card_tables(&root.join("data/sets")))
    }

    /// The tokens (`data/tokens/`).
    pub fn tokens(&mut self) -> &TokenTables {
        let root = &self.root;
        self.tokens
            .get_or_insert_with(|| token_tables(&root.join("data/tokens")))
    }

    /// The set index (`data/index.json`).
    pub fn index(&mut self) -> &SetIndex {
        let root = &self.root;
        self.index
            .get_or_insert_with(|| set_index(&root.join("data/index.json")))
    }

    /// Every card's home set (oracle id -> set code).
    pub fn homes(&mut self) -> &BTreeMap<String, String> {
        if self.homes.is_none() {
            self.tables();
            self.index();
            let homes = home_sets(self.index.as_ref().unwrap(), self.tables.as_ref().unwrap());
            self.homes = Some(homes);
        }
        self.homes.as_ref().unwrap()
    }

    /// The oracle id of the card with this constant.
    pub fn card(&mut self, constant: &str) -> Option<String> {
        self.tables().constants.get(constant).cloned()
    }

    /// The oracle id of the token with this constant.
    pub fn token(&mut self, constant: &str) -> Option<String> {
        self.tokens()
            .names
            .iter()
            .find(|(_, name)| *name == constant)
            .map(|(oid, _)| oid.clone())
    }

    /// The name of set `code` (from the set index, else the data), or the
    /// code.
    pub fn set_name(&mut self, code: &str) -> String {
        if let Some(set) = self.index().sets.get(code) {
            return set.name.clone();
        }
        self.tables()
            .sets
            .iter()
            .find(|s| s.code == code)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| code.to_string())
    }
}

/// The build script of a shard (`fn main() { mtg_engine_card_build::shard::build() }`).
pub fn build() {
    let started = std::time::SystemTime::now();
    let krate = crate::manifest_dir();
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/defs");
    // `lib.rs` too, in case something else changed it (a checkout, a
    // merge): the build rewrites it from the files.
    println!("cargo:rerun-if-changed=src/lib.rs");
    let mut data = Data::new(&repo_root(&krate));
    generate(&krate, &mut data, started);
}

/// The shard directory of set `code`, under the repository at `root`.
pub fn dir(root: &Path, code: &str) -> PathBuf {
    root.join("crates/cards/sets").join(code)
}

/// What a shard's `src/lib.rs` records.
#[derive(Default)]
pub struct Ledger {
    /// The card files placed in the shard (file stems).
    pub placed: BTreeSet<String>,
    /// `ids`: constant -> oracle id.
    pub cards: BTreeMap<String, String>,
    /// `token_ids`: constant -> oracle id.
    pub tokens: BTreeMap<String, String>,
}

/// The ledger in a shard's `lib.rs` text (line by line, so that a union
/// merge of two branches' versions still reads).
pub fn ledger(lib: &str) -> Ledger {
    let mut ledger = Ledger::default();
    #[derive(PartialEq)]
    enum Section {
        None,
        Ids,
        Tokens,
        Defs,
    }
    let mut section = Section::None;
    for line in lib.lines() {
        if line.starts_with('}') {
            section = Section::None;
        } else if line.starts_with("pub(crate) mod ids {") {
            section = Section::Ids;
        } else if line.starts_with("pub(crate) mod token_ids {") {
            section = Section::Tokens;
        } else if line == "mod defs {" {
            section = Section::Defs;
        } else if section == Section::Defs {
            if let Some(m) = line
                .trim()
                .strip_prefix("pub(crate) mod ")
                .and_then(|m| m.strip_suffix(';'))
            {
                ledger.placed.insert(m.trim_start_matches("r#").to_string());
            }
        } else if let Some(rest) = line.trim().strip_prefix("pub const ") {
            let Some((ident, rest)) = rest.split_once(':') else {
                continue;
            };
            let Some(oid) = rest.split('"').nth(1) else {
                continue;
            };
            let map = match section {
                Section::Ids => &mut ledger.cards,
                Section::Tokens => &mut ledger.tokens,
                _ => continue,
            };
            map.insert(ident.to_string(), oid.to_string());
        }
    }
    ledger
}

/// The constants a card file names: `(cards, tokens, glob)`, from every
/// `ids::X` / `ids::{X, Y}` (cards) and `token_ids::X` (tokens) in its
/// text; `glob` if it imports `ids::*`, which names nothing a build can
/// see.
pub fn references(text: &str) -> (BTreeSet<String>, BTreeSet<String>, bool) {
    let mut cards = BTreeSet::new();
    let mut tokens = BTreeSet::new();
    let mut glob = false;
    let bytes = text.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut from = 0;
    while let Some(i) = text[from..].find("ids::") {
        let at = from + i;
        from = at + 5;
        let into = if text[..at].ends_with("token_") {
            if at >= 7 && ident(bytes[at - 7]) {
                continue;
            }
            &mut tokens
        } else {
            if at > 0 && ident(bytes[at - 1]) {
                continue;
            }
            &mut cards
        };
        let rest = &text[from..];
        let names: Vec<&str> = if let Some(group) = rest.strip_prefix('{') {
            let end = group.find('}').unwrap_or(group.len());
            group[..end].split(',').map(str::trim).collect()
        } else if rest.starts_with('*') {
            glob = true;
            continue;
        } else {
            let end = rest.find(|c: char| !ident(c as u8)).unwrap_or(rest.len());
            vec![&rest[..end]]
        };
        for name in names {
            if !name.is_empty() && name != "self" {
                if name == "*" {
                    glob = true;
                } else {
                    into.insert(name.to_string());
                }
            }
        }
    }
    (cards, tokens, glob)
}

/// Rewrites the `src/lib.rs` of the shard at `krate` from its card files
/// and its current `lib.rs`, reading the data only for what that doesn't
/// record. Panics (the build fails) on a file that names no card, a card
/// file new to the shard whose home set is another, a constant that names
/// no card or token, or an `ids::*` import.
pub fn generate(krate: &Path, data: &mut Data, started: std::time::SystemTime) {
    let code = krate.file_name().unwrap().to_str().unwrap().to_string();
    let lib_path = krate.join("src/lib.rs");
    let old = ledger(&std::fs::read_to_string(&lib_path).unwrap_or_default());
    let root = data.root().to_path_buf();
    // Paths in messages: from the repository's root.
    let defs = krate.join("src/defs");
    let shown = defs.strip_prefix(&root).unwrap_or(&defs).to_path_buf();
    let stems = rust_files(&defs);
    // Constant -> the first file naming it (for messages).
    let mut card_refs: BTreeMap<String, String> = BTreeMap::new();
    let mut token_refs: BTreeMap<String, String> = BTreeMap::new();
    for stem in &stems {
        let text = std::fs::read_to_string(defs.join(format!("{stem}.rs"))).unwrap();
        let file = shown.join(format!("{stem}.rs"));
        let (cards, tokens, glob) = references(&text);
        if glob {
            panic!(
                "{}: imports `ids::*`; import the constants it uses by name",
                file.display()
            );
        }
        for c in cards {
            card_refs.entry(c).or_insert_with(|| stem.clone());
        }
        for t in tokens {
            token_refs.entry(t).or_insert_with(|| stem.clone());
        }
    }
    let mut cards = BTreeMap::new();
    let mut own = BTreeMap::new();
    for stem in &stems {
        let constant = stem.to_ascii_uppercase();
        let file = shown.join(format!("{stem}.rs"));
        let oid = match old.cards.get(&constant) {
            Some(oid) => oid.clone(),
            None => data.card(&constant).unwrap_or_else(|| {
                panic!(
                    "{}: no card in data/sets/ has this file name (a card file is named \
                     after its card's `cards::ids` constant in lower case)",
                    file.display()
                )
            }),
        };
        if !old.placed.contains(stem) {
            let home = data.homes().get(&oid).cloned().unwrap_or_default();
            if home != code {
                panic!(
                    "{}: this card's home set is {home} (the earliest-released in-scope set \
                     that prints it), so its file goes in crates/cards/sets/{home}/src/defs/; \
                     `cargo run -q -p mtg-engine-card-build -- place {}` moves it there, \
                     creating that shard if it's new",
                    file.display(),
                    file.display()
                );
            }
        }
        cards.insert(constant, oid.clone());
        own.insert(stem.clone(), oid);
    }
    for (constant, stem) in &card_refs {
        if cards.contains_key(constant) {
            continue;
        }
        let oid = match old.cards.get(constant) {
            Some(oid) => oid.clone(),
            None => data.card(constant).unwrap_or_else(|| {
                panic!(
                    "{}: `ids::{constant}` is no card in data/sets/",
                    shown.join(format!("{stem}.rs")).display()
                )
            }),
        };
        cards.insert(constant.clone(), oid);
    }
    let mut tokens = BTreeMap::new();
    for (constant, stem) in &token_refs {
        let oid = match old.tokens.get(constant) {
            Some(oid) => oid.clone(),
            None => data.token(constant).unwrap_or_else(|| {
                panic!(
                    "{}: `token_ids::{constant}` is no token in data/tokens/",
                    shown.join(format!("{stem}.rs")).display()
                )
            }),
        };
        tokens.insert(constant.clone(), oid);
    }
    write_generated(&lib_path, &render(&code, &own, &cards, &tokens), started);
}

/// A shard's `src/lib.rs`.
fn render(
    code: &str,
    own: &BTreeMap<String, String>,
    cards: &BTreeMap<String, String>,
    tokens: &BTreeMap<String, String>,
) -> String {
    let mut out = format!(
        "//! The card store's cards whose home set is `{code}`: one file per card in\n\
         //! `src/defs/`, named after the card (`crates/cards/README.md`).\n\
         //!\n\
         //! Generated by `build.rs` (`mtg_engine_card_build::shard`) from the card\n\
         //! files; not edited by hand. It keeps the constants the files name\n\
         //! (`ids`, `token_ids`) once written, so a build reads the card data only\n\
         //! for a constant named for the first time.\n\
         \n\
         #![allow(unused_imports)]\n\
         \n\
         use mtg_engine_card_helpers as helpers;\n\
         use mtg_engine_card_helpers::tokens;\n\
         use mtg_engine_core::card::CardDefinition;\n\
         \n\
         /// The cards the files name (each file's own card first of all).\n\
         #[rustfmt::skip]\n\
         #[allow(dead_code)]\n\
         pub(crate) mod ids {{\n\
         \x20   use mtg_engine_core::card::OracleId;\n"
    );
    for (constant, oid) in cards {
        let _ = writeln!(
            out,
            "    pub const {constant}: OracleId = OracleId::from_static({oid:?});"
        );
    }
    out.push_str(
        "}\n\n\
         /// The tokens the files make.\n\
         #[rustfmt::skip]\n\
         #[allow(dead_code)]\n\
         pub(crate) mod token_ids {\n\
         \x20   use mtg_engine_core::card::OracleId;\n",
    );
    for (constant, oid) in tokens {
        let _ = writeln!(
            out,
            "    pub const {constant}: OracleId = OracleId::from_static({oid:?});"
        );
    }
    // As `cargo fmt` writes a module with nothing in it, too.
    out.push_str("}\n\nmod defs {");
    if !own.is_empty() {
        out.push('\n');
    }
    for stem in own.keys() {
        let _ = writeln!(out, "    pub(crate) mod {};", module_name(stem));
    }
    out.push_str(
        "}\n\n\
         /// A card file's `card`: builds that card's definition.\n\
         pub type CardBuilder = fn() -> CardDefinition;\n\
         \n\
         /// Every card file's card: its oracle id and the function building its\n\
         /// definition, by file name.\n\
         #[rustfmt::skip]\n\
         pub static DEFS: &[(&str, CardBuilder)] = &[\n",
    );
    for (stem, oid) in own {
        let _ = writeln!(out, "    ({oid:?}, defs::{}::card),", module_name(stem));
    }
    out.push_str("];\n");
    out
}

/// The file of the card with this constant in shard `code`.
pub fn card_file(root: &Path, code: &str, constant: &str) -> PathBuf {
    dir(root, code)
        .join("src/defs")
        .join(format!("{}.rs", file_stem(constant)))
}

/// The build script of the helpers crate (`crates/cards/helpers`): writes
/// its `src/token_ids.rs`, the tokens its sources name (`token_ids::X`),
/// kept once written like a shard's constants (see the module comment).
pub fn helpers_build() {
    let started = std::time::SystemTime::now();
    let krate = crate::manifest_dir();
    println!("cargo:rerun-if-changed=build.rs");
    let src = krate.join("src");
    let out = src.join("token_ids.rs");
    // Relative, like every path a build script names: a build copied to
    // another worktree stays valid there.
    println!("cargo:rerun-if-changed=src/token_ids.rs");
    let old: BTreeMap<String, String> = std::fs::read_to_string(&out)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("pub const ")?;
            let (ident, rest) = rest.split_once(':')?;
            Some((ident.to_string(), rest.split('"').nth(1)?.to_string()))
        })
        .collect();
    let mut data = Data::new(&repo_root(&krate));
    let mut tokens = BTreeMap::new();
    for stem in rust_files(&src) {
        if stem == "token_ids" {
            continue;
        }
        let file = src.join(format!("{stem}.rs"));
        println!("cargo:rerun-if-changed=src/{stem}.rs");
        let (_, named, _) = references(&std::fs::read_to_string(&file).unwrap());
        for constant in named {
            if tokens.contains_key(&constant) {
                continue;
            }
            let oid = match old.get(&constant) {
                Some(oid) => oid.clone(),
                None => data.token(&constant).unwrap_or_else(|| {
                    panic!(
                        "{}: `token_ids::{constant}` is no token in data/tokens/",
                        file.display()
                    )
                }),
            };
            tokens.insert(constant, oid);
        }
    }
    let mut text = String::from(
        "//! The tokens the helpers name (`token_ids::X`). Generated by `build.rs`\n\
         //! (`mtg_engine_card_build::shard::helpers_build`) from the sources; not\n\
         //! edited by hand. A constant is kept once written, so a build reads the\n\
         //! token data only for a token named for the first time.\n\
         \n\
         use mtg_engine_core::card::OracleId;\n\n",
    );
    for (constant, oid) in &tokens {
        let _ = writeln!(
            text,
            "pub const {constant}: OracleId = OracleId::from_static({oid:?});"
        );
    }
    write_generated(&out, &text, started);
}
