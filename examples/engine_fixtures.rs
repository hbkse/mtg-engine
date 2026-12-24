//! Writes the engine suite's fixture cards: the card definitions the engine
//! tests play with, as data, so the engine suite runs on `mtg_engine_core`
//! alone and a card edit neither rebuilds nor reruns it.
//!
//! `cargo run --example engine_fixtures` reads the engine suite's sources
//! (`crates/testing/tests/engine/*.rs`) and the harness
//! (`crates/testing/src/`) and finds every card and token they name: an
//! `ids` or `token_ids` constant, a string that is a card's name (any case,
//! as `registry::card_name` reads it) or an oracle id. To those it adds
//! what the found cards name in turn (an oracle id or a card's name in a
//! definition: a meld partner, a named card) and the tokens rules code
//! makes (an oracle id in `crates/core/src/`). It writes them, from the
//! card store as it is now, to `crates/testing/tests/engine/fixtures/`:
//! each card's and token's `CardDefinition` as JSON (`cards/`, `tokens/`,
//! named after its constant), and `mod.rs`, which declares the constants
//! (`ids`, `token_ids`) and tables of the definitions, their Oracle text,
//! printings and blocked or excluded status. Deterministic.
//!
//! Run it after adding a test that names a card the fixtures lack. A
//! fixture is a snapshot: a card already in the fixtures keeps the
//! definition it has, whatever happens to the card in the store, so the
//! engine tests keep testing what they were written against; `--refresh`
//! retakes every definition from the store (after a change to the
//! vocabulary's serialized shape, say, which the old JSON no longer
//! reads as). Cards the sources no longer name are dropped. `--check`
//! writes nothing and fails if the fixtures lack a card the sources name.

use mtg_engine::cards;
use mtg_engine::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

const ENGINE: &str = "crates/testing/tests/engine";

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n != "fixtures") {
                rust_files(&p, out);
            }
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// The string literals of Rust source (plain ones; escapes kept as written).
fn string_literals(src: &str) -> Vec<String> {
    let mut out = vec![];
    let b = src.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                // A comment: skip the line.
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'\'' => {
                // A char literal ('"') or a lifetime: skip a quoted char.
                if b.get(i + 2) == Some(&b'\'') {
                    i += 3;
                    continue;
                }
                if b.get(i + 1) == Some(&b'\\') && b.get(i + 3) == Some(&b'\'') {
                    i += 4;
                    continue;
                }
                i += 1;
            }
            b'"' => {
                let start = i + 1;
                let mut j = start;
                while j < b.len() && b[j] != b'"' {
                    if b[j] == b'\\' {
                        j += 1;
                    }
                    j += 1;
                }
                out.push(src[start..j.min(b.len())].to_string());
                i = j + 1;
            }
            _ => i += 1,
        }
    }
    out
}

/// The identifiers in upper case of Rust source.
fn constants(src: &str) -> BTreeSet<String> {
    src.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| {
            w.len() > 1
                && w.starts_with(|c: char| c.is_ascii_uppercase())
                && w.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        })
        .map(str::to_string)
        .collect()
}

/// The oracle ids (UUIDs) in a text.
fn uuids(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = vec![];
    if b.len() < 36 {
        return out;
    }
    let shape = |s: &[u8]| {
        s.iter().enumerate().all(|(k, c)| match k {
            8 | 13 | 18 | 23 => *c == b'-',
            _ => c.is_ascii_hexdigit() && !c.is_ascii_uppercase(),
        })
    };
    let mut i = 0;
    while i + 36 <= b.len() {
        if shape(&b[i..i + 36]) {
            out.push(text[i..i + 36].to_string());
            i += 36;
        } else {
            i += 1;
        }
    }
    out
}

/// Every name a card answers to (rule 201.4, as `registry::card_name`),
/// lower case → the card's oracle id.
fn names_of_every_card() -> HashMap<String, OracleId> {
    let mut names = HashMap::new();
    for (id, _) in cards::implemented() {
        let c = cards::card(&id).unwrap();
        for n in std::iter::once(&c)
            .chain(c.prepare_spell.as_deref())
            .chain(c.back_face_definition())
            .chain(c.bottom_half())
            .chain(c.inset_spell.as_deref())
            .flat_map(|c| c.names())
        {
            names.entry(n.to_lowercase()).or_insert_with(|| id.clone());
        }
    }
    // The data's names too: a card with faces under its full name.
    for (name, id) in cards::names() {
        let id = OracleId::new(*id);
        if cards::card(&id).is_some() {
            names.entry(name.to_lowercase()).or_insert(id);
        }
    }
    names
}

fn main() {
    let check = std::env::args().any(|a| a == "--check");
    let refresh = std::env::args().any(|a| a == "--refresh");
    let card_constants: HashMap<&str, &str> = cards::constants::CARDS.iter().copied().collect();
    let token_constants: HashMap<&str, &str> = cards::constants::TOKENS.iter().copied().collect();
    let card_constant_of: HashMap<&str, &str> = cards::constants::CARDS
        .iter()
        .map(|(c, id)| (*id, *c))
        .collect();
    let token_constant_of: HashMap<&str, &str> = cards::constants::TOKENS
        .iter()
        .map(|(c, id)| (*id, *c))
        .collect();
    let names = names_of_every_card();

    let mut files = vec![];
    rust_files(Path::new(ENGINE), &mut files);
    rust_files(Path::new("crates/testing/src"), &mut files);
    let mut core = vec![];
    rust_files(Path::new("crates/core/src"), &mut core);

    let mut wanted_cards: BTreeSet<String> = BTreeSet::new();
    let mut wanted_tokens: BTreeSet<String> = BTreeSet::new();
    // Every oracle id the sources name: a card, a token, or nothing.
    let mut ids_named: BTreeSet<String> = BTreeSet::new();
    let add_id = |id: &str, cards: &mut BTreeSet<String>, tokens: &mut BTreeSet<String>| {
        if card_constant_of.contains_key(id) {
            cards.insert(id.to_string());
        } else if token_constant_of.contains_key(id) {
            tokens.insert(id.to_string());
        }
    };
    for f in &files {
        let src = std::fs::read_to_string(f).unwrap();
        for c in constants(&src) {
            if let Some(id) = card_constants.get(c.as_str()) {
                wanted_cards.insert(id.to_string());
            }
            if let Some(id) = token_constants.get(c.as_str()) {
                wanted_tokens.insert(id.to_string());
            }
        }
        for lit in string_literals(&src) {
            if let Some(id) = names.get(lit.trim().to_lowercase().as_str()) {
                wanted_cards.insert(id.to_string());
            }
            for id in uuids(&lit) {
                ids_named.insert(id.clone());
                add_id(&id, &mut wanted_cards, &mut wanted_tokens);
            }
        }
    }
    for f in &core {
        let src = std::fs::read_to_string(f).unwrap();
        for lit in string_literals(&src) {
            for id in uuids(&lit) {
                add_id(&id, &mut wanted_cards, &mut wanted_tokens);
            }
        }
    }

    // What the found definitions name in turn, until nothing new.
    // A fixture already written stays as it is, unless `--refresh`.
    let dir = Path::new(ENGINE).join("fixtures");
    let kept = |file: &str| -> Option<String> {
        if refresh {
            return None;
        }
        std::fs::read_to_string(dir.join(file)).ok()
    };
    let mut defs: BTreeMap<String, String> = BTreeMap::new();
    let mut token_defs: BTreeMap<String, String> = BTreeMap::new();
    loop {
        let mut new = false;
        for id in wanted_cards.clone() {
            if defs.contains_key(&id) {
                continue;
            }
            let file = format!(
                "cards/{}.json",
                card_constant_of[id.as_str()].to_lowercase()
            );
            let json = match kept(&file) {
                Some(json) => json,
                None => match cards::card(&OracleId::new(&id)) {
                    Some(card) => serde_json::to_string_pretty(&card).unwrap() + "\n",
                    // Blocked or excluded: only its status is a fixture.
                    None => continue,
                },
            };
            let value: serde_json::Value = serde_json::from_str(&json).unwrap();
            let mut strings = vec![];
            collect_strings(&value, &mut strings);
            for s in strings {
                for u in uuids(&s) {
                    add_id(&u, &mut wanted_cards, &mut wanted_tokens);
                }
                if let Some(other) = names.get(s.trim().to_lowercase().as_str()) {
                    wanted_cards.insert(other.to_string());
                }
            }
            defs.insert(id, json);
            new = true;
        }
        for id in wanted_tokens.clone() {
            if token_defs.contains_key(&id) {
                continue;
            }
            let file = format!(
                "tokens/{}.json",
                token_constant_of[id.as_str()].to_lowercase()
            );
            let json = match kept(&file) {
                Some(json) => json,
                None => match cards::tokens::token(&OracleId::new(&id)) {
                    Some(token) => serde_json::to_string_pretty(&token).unwrap() + "\n",
                    None => continue,
                },
            };
            let value: serde_json::Value = serde_json::from_str(&json).unwrap();
            let mut strings = vec![];
            collect_strings(&value, &mut strings);
            for s in strings {
                for u in uuids(&s) {
                    add_id(&u, &mut wanted_cards, &mut wanted_tokens);
                }
            }
            token_defs.insert(id, json);
            new = true;
        }
        if !new {
            break;
        }
    }

    if check {
        let mut missing = vec![];
        for id in defs.keys() {
            let file = dir.join(format!(
                "cards/{}.json",
                card_constant_of[id.as_str()].to_lowercase()
            ));
            if !file.exists() {
                missing.push(card_constant_of[id.as_str()]);
            }
        }
        for id in token_defs.keys() {
            let file = dir.join(format!(
                "tokens/{}.json",
                token_constant_of[id.as_str()].to_lowercase()
            ));
            if !file.exists() {
                missing.push(token_constant_of[id.as_str()]);
            }
        }
        if !missing.is_empty() {
            eprintln!(
                "the engine fixtures lack {}: run `cargo run --example engine_fixtures`",
                missing.join(", ")
            );
            std::process::exit(1);
        }
        println!("the engine fixtures have every card the engine suite names");
        return;
    }

    let _ = std::fs::remove_dir_all(dir.join("cards"));
    let _ = std::fs::remove_dir_all(dir.join("tokens"));
    std::fs::create_dir_all(dir.join("cards")).unwrap();
    std::fs::create_dir_all(dir.join("tokens")).unwrap();

    let mut m = String::from(
        "//! The engine suite's fixture cards: generated by `cargo run --example\n\
         //! engine_fixtures` (see there) from the card store; don't edit. Each\n\
         //! definition is the JSON file named after its constant.\n\n\
         #![allow(dead_code, unused_imports)]\n\n\
         use mtg_engine::card::OracleId;\n\
         use mtg_engine::registry::{Blocked, Excluded, Exclusion};\n\n",
    );
    // Constants: every fixture card, and every card the sources name.
    let mut card_ids: BTreeSet<&str> = defs.keys().map(String::as_str).collect();
    for id in &wanted_cards {
        card_ids.insert(id);
    }
    let mut consts: Vec<(&str, &str)> = card_ids
        .iter()
        .map(|id| (card_constant_of[id], *id))
        .collect();
    consts.sort();
    m.push_str("/// The fixture cards' oracle ids, named as in `cards::ids`.\npub mod ids {\n    use super::OracleId;\n");
    for (c, id) in &consts {
        let _ = writeln!(
            m,
            "    pub const {c}: OracleId = OracleId::from_static({id:?});"
        );
    }
    m.push_str("}\n\n");
    let mut tconsts: Vec<(&str, &str)> = token_defs
        .keys()
        .map(|id| (token_constant_of[id.as_str()], id.as_str()))
        .collect();
    tconsts.sort();
    m.push_str("/// The fixture tokens' oracle ids, named as in `cards::token_ids`.\npub mod token_ids {\n    use super::OracleId;\n");
    for (c, id) in &tconsts {
        let _ = writeln!(
            m,
            "    pub const {c}: OracleId = OracleId::from_static({id:?});"
        );
    }
    m.push_str("}\n\n");

    m.push_str("/// (oracle id, definition as JSON), by oracle id.\npub const CARDS: &[(&str, &str)] = &[\n");
    for (id, json) in &defs {
        let file = format!(
            "cards/{}.json",
            card_constant_of[id.as_str()].to_lowercase()
        );
        std::fs::write(dir.join(&file), json).unwrap();
        let _ = writeln!(m, "    ({id:?}, include_str!({file:?})),");
    }
    m.push_str("];\n\n/// (oracle id, definition as JSON), by oracle id.\npub const TOKENS: &[(&str, &str)] = &[\n");
    for (id, json) in &token_defs {
        let file = format!(
            "tokens/{}.json",
            token_constant_of[id.as_str()].to_lowercase()
        );
        std::fs::write(dir.join(&file), json).unwrap();
        let _ = writeln!(m, "    ({id:?}, include_str!({file:?})),");
    }
    m.push_str("];\n\n/// (name, oracle id) of the cards, each under its full name and each face's, by name.\npub const NAMES: &[(&str, &str)] = &[\n");
    for (name, id) in cards::names() {
        if defs.contains_key(*id) {
            let _ = writeln!(m, "    ({name:?}, {id:?}),");
        }
    }
    m.push_str("];\n\n/// (oracle id, Oracle text) of the cards and tokens, by oracle id.\npub const ORACLE_TEXT: &[(&str, &str)] = &[\n");
    let mut all_ids: Vec<&String> = defs.keys().chain(token_defs.keys()).collect();
    all_ids.sort();
    for id in all_ids {
        if let Some(text) = cards::oracle_text(&OracleId::new(id)) {
            let _ = writeln!(m, "    ({id:?}, {text:?}),");
        }
    }
    m.push_str("];\n\n/// (oracle id, set, collector number) of the cards' printings.\npub const PRINTINGS: &[(&str, &str, &str)] = &[\n");
    for id in defs.keys() {
        for p in cards::printings_of(&OracleId::new(id)) {
            let _ = writeln!(m, "    ({id:?}, {:?}, {:?}),", p.set, p.collector_number);
        }
    }
    m.push_str(
        "];\n\n/// The blocked cards the sources name.\npub static BLOCKED: &[Blocked] = &[\n",
    );
    for b in cards::blocked() {
        if wanted_cards.contains(b.card.as_str()) || ids_named.contains(b.card.as_str()) {
            let _ = writeln!(
                m,
                "    Blocked {{ card: ids::{}, needs: {:?} }},",
                card_constant_of[b.card.as_str()],
                b.needs
            );
        }
    }
    m.push_str(
        "];\n\n/// The excluded cards the sources name.\npub static EXCLUDED: &[Excluded] = &[\n",
    );
    for e in cards::excluded() {
        if wanted_cards.contains(e.card.as_str()) || ids_named.contains(e.card.as_str()) {
            let _ = writeln!(
                m,
                "    Excluded {{ card: ids::{}, reason: Exclusion::{:?} }},",
                card_constant_of[e.card.as_str()],
                e.reason
            );
        }
    }
    m.push_str("];\n");
    std::fs::write(dir.join("mod.rs"), m).unwrap();
    println!(
        "wrote {} cards and {} tokens to {}",
        defs.len(),
        token_defs.len(),
        dir.display()
    );
}

fn collect_strings(v: &serde_json::Value, out: &mut Vec<String>) {
    match v {
        serde_json::Value::String(s) => out.push(s.clone()),
        serde_json::Value::Array(a) => a.iter().for_each(|x| collect_strings(x, out)),
        serde_json::Value::Object(o) => o.values().for_each(|x| collect_strings(x, out)),
        _ => {}
    }
}
