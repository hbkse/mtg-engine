//! Generates the tables built from the card data (`data/` at the repository
//! root) into `OUT_DIR`, so that no generated table is committed. Only data
//! goes in: this crate knows nothing of the card store, so a card edit never
//! reruns this script, and fetching data rebuilds this crate (and the
//! aggregator over it) but no shard.
//!
//! - `ids.rs` (included by `cards::ids`): one `OracleId` constant per card
//!   in `data/sets/*.json`. A card printed in several sets (a reprint) gets
//!   one constant, listed under the first set (by file name) that has it.
//!   Constants are named from the card name (`const_name`:
//!   SCREAMING_SNAKE_CASE, ASCII only).
//! - `sets.rs` (included by the crate root): `SETS`, every set in the data
//!   with its printings in collector-number order and the card each prints,
//!   its release date and size from the set index; the aggregator adds each
//!   card's status for the set manifests.
//! - `names.rs`: `NAMES`, every card name in the data (and each face's
//!   name) with its oracle id, by name.
//! - `homes.rs`: `HOMES`, every card's home set (`data::home_sets` in
//!   `mtg-engine-card-build`), by oracle id.
//! - `token_ids.rs` (included by `cards::token_ids`): one `OracleId`
//!   constant per token (and emblem) in `data/tokens/*.json`, named from
//!   its name; tokens sharing a name are told apart (`token_names`).
//! - `token_printings.rs` (included by `cards::token_printings`): every
//!   token printing, as (card set, token set, collector number, oracle id):
//!   `data/tokens/<card set>.json` holds that card set's token set.
//! - `constants.rs` (included by `cards::constants`): every `ids` and
//!   `token_ids` constant by name, with its oracle id.
//! - `display.json` (`cards::display_json`): what a client shows of every
//!   card and token in the data (Oracle text, type line, image id; see
//!   `display_data`).
//! - `languages.rs`: the language packs of this build.
//!
//! The build fails if two different cards (or tokens) get the same constant
//! name, or if the printings of one card disagree about its oracle
//! characteristics (name, mana cost, type line, oracle text).

use mtg_engine_card_build::data::{
    SetIndex, Tables, TokenTables, card_tables, home_sets, set_index, str_field, token_tables,
};
use mtg_engine_card_build::{repo_root, sorted_entries, write};
use serde_json::Value;
use std::fmt::Write as _;
use std::path::Path;

fn main() {
    let root = repo_root(&mtg_engine_card_build::manifest_dir());
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=build.rs");
    for watched in [
        "data/sets",
        "data/tokens",
        "data/index.json",
        "languages",
        "data/languages",
    ] {
        println!("cargo:rerun-if-changed=../../../{watched}");
    }
    let tables = card_tables(&root.join("data/sets"));
    let tokens = token_tables(&root.join("data/tokens"));
    let index = set_index(&root.join("data/index.json"));
    write(&out.join("ids.rs"), &tables.ids);
    let token_ids = token_ids(&tokens);
    write(&out.join("token_ids.rs"), &token_ids);
    write(&out.join("token_printings.rs"), &token_printings(&tokens));
    write(
        &out.join("constants.rs"),
        &constant_tables(&tables, &token_ids),
    );
    write(&out.join("names.rs"), &names(&tables));
    write(&out.join("sets.rs"), &sets(&tables, &index));
    write(&out.join("homes.rs"), &homes(&tables, &index));
    write(
        &out.join("display.json"),
        &display_data(&root.join("data/sets"), &root.join("data/tokens")),
    );
    write(&out.join("languages.rs"), &language_packs(&root, &out));
}

/// `token_ids.rs`: one constant per token, by constant name.
fn token_ids(tokens: &TokenTables) -> String {
    let mut ids = String::from("use mtg_engine_core::card::OracleId;\n");
    let mut by_name: Vec<(&String, &String)> =
        tokens.names.iter().map(|(oid, n)| (n, oid)).collect();
    by_name.sort();
    for (ident, oid) in by_name {
        let c = &tokens.tokens[oid].0;
        let pt = match (c["power"].as_str(), c["toughness"].as_str()) {
            (Some(p), Some(t)) => format!(", {p}/{t}"),
            _ => String::new(),
        };
        let colors: Vec<&str> = c["colors"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let colors = match colors.join("") {
            s if s.is_empty() => "colorless".to_string(),
            s => s,
        };
        let text = str_field(c, "oracle_text").replace('\n', " ");
        let text = if text.is_empty() {
            String::new()
        } else {
            format!(": {text}")
        };
        let _ = writeln!(
            ids,
            "/// {} ({}{pt}, {colors}){text}\n\
             pub const {ident}: OracleId = OracleId::from_static({oid:?});",
            str_field(c, "name"),
            str_field(c, "type_line"),
        );
    }
    ids
}

/// `token_printings.rs`: `TOKEN_PRINTINGS`.
fn token_printings(tokens: &TokenTables) -> String {
    let mut out = String::from(
        "use super::token_ids::*;\nuse mtg_engine_core::card::OracleId;\n\n\
         pub const TOKEN_PRINTINGS: &[(&str, &str, &str, OracleId)] = &[\n",
    );
    for (card_set, token_set, number, oid) in &tokens.printings {
        let _ = writeln!(
            out,
            "    ({card_set:?}, {token_set:?}, {number:?}, {}),",
            tokens.names[oid]
        );
    }
    out.push_str("];\n");
    out
}

/// `constants.rs`: every `ids` and `token_ids` constant by name, with its
/// oracle id (for tools that read sources, such as the engine suite's
/// fixture generator, and the card suite's check of the shards' constants).
fn constant_tables(tables: &Tables, token_ids: &str) -> String {
    let mut out = String::from("pub const CARDS: &[(&str, &str)] = &[\n");
    for (ident, oid) in &tables.constants {
        let _ = writeln!(out, "    ({ident:?}, {oid:?}),");
    }
    out.push_str("];\npub const TOKENS: &[(&str, &str)] = &[\n");
    for line in token_ids.lines() {
        if let Some(rest) = line.strip_prefix("pub const ") {
            let (ident, rest) = rest.split_once(':').unwrap();
            let oid = rest.split('"').nth(1).unwrap();
            let _ = writeln!(out, "    ({ident:?}, {oid:?}),");
        }
    }
    out.push_str("];\n");
    out
}

/// `names.rs`: `NAMES`.
fn names(tables: &Tables) -> String {
    let mut out = String::from(
        "/// Every card name in the data with its oracle id, by name.\n\
         const NAMES: &[(&str, &str)] = &[\n",
    );
    for (name, oid) in &tables.names {
        let _ = writeln!(out, "    ({name:?}, {oid:?}),");
    }
    out.push_str("];\n");
    out
}

/// `homes.rs`: `HOMES`, oracle id -> home set, by oracle id.
fn homes(tables: &Tables, index: &SetIndex) -> String {
    let mut out = String::from(
        "/// Every card's home set, by oracle id.\n\
         const HOMES: &[(&str, &str)] = &[\n",
    );
    for (oid, code) in home_sets(index, tables) {
        let _ = writeln!(out, "    ({oid:?}, {code:?}),");
    }
    out.push_str("];\n");
    out
}

/// `sets.rs`: `SETS`, every set in the data by set code: its printings with
/// their cards, its release date and size from the set index.
fn sets(tables: &Tables, index: &SetIndex) -> String {
    let mut sets: Vec<_> = tables.sets.iter().collect();
    sets.sort_by(|a, b| a.code.cmp(&b.code));
    let mut out = String::from(
        "use crate::ids::*;\n\n\
         /// Every set in `data/sets/`, by set code.\n\
         pub const SETS: &[SetData] = &[\n",
    );
    for set in sets {
        let (released, size) = index
            .sets
            .get(&set.code)
            .map(|s| (s.released.clone(), s.cards.as_ref().map(Vec::len)))
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "    SetData {{\n        code: {:?},\n        name: {:?},\n        released: {:?},\n        size: {:?},\n        entries: &[",
            set.code, set.name, released, size
        );
        for (number, constant, _) in &set.entries {
            let _ = writeln!(out, "            ({number:?}, {constant}),");
        }
        out.push_str("        ],\n    },\n");
    }
    out.push_str("];\n");
    out
}

/// `languages.rs` (`cards::language_pack`): the language packs this build
/// includes, each `languages/<tag>/*.ftl` (the engine's words, written into
/// `OUT_DIR/<tag>.ftl` as one text) and `data/languages/<tag>.json` (the
/// cards' words, `scripts/fetch_language.py`), for each language whose
/// feature, `lang-<tag>`, is on: a program opts into the languages it
/// wants.
fn language_packs(root: &Path, out: &Path) -> String {
    let mut code = String::from(
        "// Generated by build.rs: the language packs of this build (tag, catalog, card text).\n\
         pub static LANGUAGE_PACKS: &[(&str, &str, &str)] = &[\n",
    );
    for dir in sorted_entries(&root.join("languages")) {
        if !dir.is_dir() {
            continue;
        }
        let tag = dir.file_name().unwrap().to_string_lossy().to_string();
        let feature = format!(
            "CARGO_FEATURE_LANG_{}",
            tag.to_uppercase().replace('-', "_")
        );
        if std::env::var_os(&feature).is_none() {
            continue;
        }
        let catalog: String = sorted_entries(&dir)
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "ftl"))
            .map(|p| std::fs::read_to_string(&p).unwrap() + "\n")
            .collect();
        write(&out.join(format!("{tag}.ftl")), &catalog);
        // The card text is copied beside the catalog, so the generated code
        // names only OUT_DIR, never a path of the source tree.
        let cards = std::fs::read_to_string(root.join(format!("data/languages/{tag}.json")))
            .unwrap_or_else(|_| "{}".to_string());
        write(&out.join(format!("{tag}.json")), &cards);
        code.push_str(&format!(
            "    ({tag:?}, include_str!(concat!(env!(\"OUT_DIR\"), \"/{tag}.ftl\")), \
             include_str!(concat!(env!(\"OUT_DIR\"), \"/{tag}.json\"))),\n"
        ));
    }
    code.push_str("];\n");
    code
}

/// The tokens whose data lacks the Phyrexian type that the Oracle text of
/// every card making them gives them (Wurmcoil Engine, living weapon's Germ),
/// by token oracle id: shown with it, in the type line and so in the name.
const PHYREXIAN_TOKENS: &[&str] = &[
    "bb549594-35f6-4ac6-9f1f-cfb35784d99e", // Germ
    "5769718d-6781-4919-bc9b-245e9e0cb507", // Insect with infect
    "5e3f41f7-9b42-437a-a9f9-f09250b083db", // Wurm with deathtouch
    "1b9ccdd7-4935-45e2-bb16-b09870dd965d", // Wurm with lifelink
];

/// Rule 111.4: a token's name, from the one Scryfall's data gives and its
/// type line: a token named by nothing but its subtypes ("Soldier") is their
/// "Soldier Token", as the engine names it (`token_name` in core's card.rs);
/// one that's a copy of a card ("Gingerbrute Token") has the card's name;
/// of a double-faced token, each face's ("Incubator Token // ...").
fn token_name(name: &str, type_line: &str) -> String {
    let lines: Vec<&str> = type_line.split(" // ").collect();
    let names: Vec<&str> = name.split(" // ").collect();
    names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let line = lines.get(i).unwrap_or(&"");
            match line.split_once('—') {
                Some((_, subtypes)) if subtypes.trim() == *name => format!("{name} Token"),
                _ => name.strip_suffix(" Token").unwrap_or(name).to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(" // ")
}

/// `display.json` (`cards::display_json`): what a client shows of every card
/// and token in the data, which the rules definitions don't carry (Oracle
/// text, type line, rarity, the Scryfall id of the default image):
///
/// `{ "sets": { code: name }, "cards": { oracle id: card }, "tokens": {
/// token oracle id: token } }`, a card `{ name, mana_cost, mana_value,
/// type_line, text, colors, power, toughness, loyalty, rarity, layout,
/// scryfall, sets, faces? }` (`layout`: Scryfall's, "normal", "split",
/// "adventure", "saga", "transform", ..., so a client can show split cards
/// and Rooms landscape; `text`: a card with faces and no text of its own has
/// each face's, joined by "\n//\n"; `colors`: color letters; `sets`: the
/// codes of the sets printing it, the default printing's first; `faces`:
/// each face's `{ name, mana_cost, type_line, text, power, toughness,
/// loyalty }`, for a card with faces), a token `{ name, scryfall, face?,
/// type_line, text, colors, power, toughness, printings, faces? }`
/// (`printings`: every printing, `[card set, token set, collector number,
/// Scryfall id]`, the card set being the set whose token set prints it, so
/// a client can list a set's tokens as that set prints them; `face: "back"` when its default image is the
/// back face of a double-faced token, `face: "flipped"` when it's the
/// second half of a flip pair of tokens printed on one card, the image
/// upside down; `faces` as a card's, for a double-faced token). A card's or
/// token's default printing is
/// its first in the data (by file name, then file order); a state naming a
/// printing (`CardDefinition::printing`) shows that one instead. Display
/// only: nothing in the engine reads it.
fn display_data(sets_dir: &Path, tokens_dir: &Path) -> String {
    use serde_json::{Map, json};
    let json_files = |dir: &Path| -> Vec<Vec<Value>> {
        sorted_entries(dir)
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .map(|path| {
                let text = std::fs::read_to_string(&path).unwrap();
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
            })
            .collect()
    };
    let text_of = |c: &Value| str_field(c, "oracle_text").to_string();
    let face = |f: &Value| {
        json!({
            "name": str_field(f, "name"),
            "mana_cost": str_field(f, "mana_cost"),
            "type_line": str_field(f, "type_line"),
            "text": text_of(f),
            "power": f["power"],
            "toughness": f["toughness"],
            "loyalty": f["loyalty"],
        })
    };
    let mut sets = Map::new();
    let mut cards = Map::new();
    for file in json_files(sets_dir) {
        for c in &file {
            let set = str_field(c, "set");
            sets.insert(set.to_string(), json!(str_field(c, "set_name")));
            let id = str_field(c, "oracle_id");
            if let Some(known) = cards.get_mut(id) {
                let printed_in = known["sets"].as_array_mut().unwrap();
                if !printed_in.iter().any(|s| s == set) {
                    printed_in.push(json!(set));
                }
                continue;
            }
            let faces: Vec<Value> = c["card_faces"].as_array().cloned().unwrap_or_default();
            let text = match c["oracle_text"].as_str() {
                Some(text) => text.to_string(),
                None => faces.iter().map(text_of).collect::<Vec<_>>().join("\n//\n"),
            };
            let colors: Vec<Value> = match c["colors"].as_array() {
                Some(colors) => colors.clone(),
                None => {
                    let mut all: Vec<Value> = vec![];
                    for color in faces
                        .iter()
                        .filter_map(|f| f["colors"].as_array())
                        .flatten()
                    {
                        if !all.contains(color) {
                            all.push(color.clone());
                        }
                    }
                    all
                }
            };
            let first = faces.first().unwrap_or(&Value::Null);
            let or_first = |field: &str| match &c[field] {
                Value::Null => first[field].clone(),
                v => v.clone(),
            };
            let type_line = match c["type_line"].as_str() {
                Some(t) => t.to_string(),
                None => faces
                    .iter()
                    .map(|f| str_field(f, "type_line"))
                    .collect::<Vec<_>>()
                    .join(" // "),
            };
            let mut card = json!({
                "name": str_field(c, "name"),
                "mana_cost": or_first("mana_cost").as_str().unwrap_or(""),
                "mana_value": c["cmc"].as_f64().unwrap_or(0.0),
                "type_line": type_line,
                "text": text,
                "colors": colors,
                "power": or_first("power"),
                "toughness": or_first("toughness"),
                "loyalty": or_first("loyalty"),
                "rarity": str_field(c, "rarity"),
                "layout": str_field(c, "layout"),
                "scryfall": str_field(c, "id"),
                "sets": [set],
            });
            if !faces.is_empty() {
                card["faces"] = faces.iter().map(face).collect();
            }
            cards.insert(id.to_string(), card);
        }
    }
    let mut tokens = Map::new();
    // `data/tokens/<card set>.json`: that card set's tokens.
    let token_files: Vec<(String, Vec<Value>)> = sorted_entries(tokens_dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|path| {
            let text = std::fs::read_to_string(&path).unwrap();
            let set = path.file_stem().unwrap().to_string_lossy().into_owned();
            (
                set,
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
            )
        })
        .collect();
    for (card_set, file) in &token_files {
        for t in file {
            let id = str_field(t, "oracle_id");
            let mut t = t.clone();
            if PHYREXIAN_TOKENS.contains(&id) {
                t["name"] = json!(format!("Phyrexian {}", str_field(&t, "name")));
                t["type_line"] = json!(str_field(&t, "type_line").replace("— ", "— Phyrexian "));
            }
            let t = &t;
            let printing = json!([
                card_set,
                str_field(t, "set"),
                str_field(t, "collector_number"),
                str_field(t, "id")
            ]);
            if let Some(known) = tokens.get_mut(id) {
                known["printings"].as_array_mut().unwrap().push(printing);
                continue;
            }
            let faces: Vec<Value> = t["card_faces"].as_array().cloned().unwrap_or_default();
            let text = match t["oracle_text"].as_str() {
                Some(text) => text.to_string(),
                None => faces.iter().map(text_of).collect::<Vec<_>>().join("\n//\n"),
            };
            let mut token = json!({
                "name": token_name(str_field(t, "name"), str_field(t, "type_line")),
                "scryfall": str_field(t, "id"),
                "type_line": str_field(t, "type_line"),
                "text": text,
                "colors": t["colors"].as_array().cloned().unwrap_or_default(),
                "power": t["power"],
                "toughness": t["toughness"],
                "printings": [printing],
            });
            if t["face"].as_u64().unwrap_or(0) > 0 {
                token["face"] = if str_field(t, "layout") == "flip" {
                    json!("flipped")
                } else {
                    json!("back")
                };
            }
            // A double-faced token (rule 111.10i): each face, so a client
            // shows the one that's up and the other.
            if !faces.is_empty() {
                token["faces"] = faces
                    .iter()
                    .map(|f| {
                        let mut shown = face(f);
                        shown["name"] =
                            json!(token_name(str_field(f, "name"), str_field(f, "type_line")));
                        shown
                    })
                    .collect();
            }
            tokens.insert(id.to_string(), token);
        }
    }
    serde_json::to_string(&json!({ "sets": sets, "cards": cards, "tokens": tokens })).unwrap()
}
