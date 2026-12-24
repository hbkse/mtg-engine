//! Reading the card data: the cards (`data/sets/*.json`, one file per set,
//! every printing), the tokens (`data/tokens/*.json`, a card set's token
//! set) and the set index (`data/index.json`, every set Scryfall has, and
//! for the in-scope ones the cards each prints).

use crate::{const_name, sorted_entries};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const ORACLE_FIELDS: [&str; 4] = ["name", "mana_cost", "type_line", "oracle_text"];

pub fn str_field<'a>(card: &'a Value, field: &str) -> &'a str {
    card[field].as_str().unwrap_or("")
}

/// The oracle characteristic `field`, with a missing field and `null` alike.
fn oracle_field<'a>(card: &'a Value, field: &str) -> Option<&'a Value> {
    card.get(field).filter(|v| !v.is_null())
}

/// The JSON files of `dir`, by file name, parsed: (path, entries).
pub fn json_files(dir: &Path) -> Vec<(PathBuf, Vec<Value>)> {
    sorted_entries(dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|path| {
            let text = std::fs::read_to_string(&path).unwrap();
            let entries =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            (path, entries)
        })
        .collect()
}

/// What `card_tables` reads from the data files.
pub struct Tables {
    /// `ids.rs` (`cards::ids`): one constant per card, under the first set
    /// (by file name) that prints it.
    pub ids: String,
    /// Every set in the data, by file name.
    pub sets: Vec<SetData>,
    /// Constant name -> oracle id.
    pub constants: BTreeMap<String, String>,
    /// Oracle id -> its constant and first entry in the data.
    pub cards: BTreeMap<String, (String, Value)>,
    /// (card name, oracle id), by name.
    pub names: Vec<(String, String)>,
}

/// A set's printings in the data.
pub struct SetData {
    /// Its code (`fdn`).
    pub code: String,
    /// Its name (`Foundations`).
    pub name: String,
    /// Every printing: (collector number, card constant, oracle id), in
    /// collector-number order.
    pub entries: Vec<(String, String, String)>,
}

/// The card tables of the data files in `dir` (`data/sets/`). The build
/// fails if two different cards get the same constant name, or if the
/// printings of one card disagree about its oracle characteristics (name,
/// mana cost, type line, oracle text).
pub fn card_tables(dir: &Path) -> Tables {
    let mut ids = String::from("use mtg_engine_core::card::OracleId;\n");
    let mut sets = vec![];
    let mut constants: BTreeMap<String, String> = BTreeMap::new(); // constant -> oracle id
    // oracle id -> (constant, first entry, file)
    let mut seen: BTreeMap<String, (String, Value, PathBuf)> = BTreeMap::new();
    for (path, cards) in json_files(dir) {
        if cards.is_empty() {
            continue;
        }
        let mut by_name: Vec<&Value> = cards.iter().collect();
        by_name.sort_by(|a, b| str_field(a, "name").cmp(str_field(b, "name")));
        let mut header_written = false;
        for c in by_name {
            let oid = str_field(c, "oracle_id").to_string();
            let name = str_field(c, "name");
            if let Some((_, first, first_path)) = seen.get(&oid) {
                // A card with faces (a double-faced card, rule 712.6) has
                // its characteristics on each face.
                let faces = |c: &'_ Value| -> Vec<Value> {
                    match c["card_faces"].as_array() {
                        Some(faces) => faces.clone(),
                        None => vec![c.clone()],
                    }
                };
                let (a, b) = (faces(first), faces(c));
                if a.len() != b.len() {
                    panic!(
                        "{name:?}: faces differ between {} and {}",
                        first_path.display(),
                        path.display()
                    );
                }
                for (a, b) in a.iter().zip(&b) {
                    for field in ORACLE_FIELDS {
                        if oracle_field(a, field) != oracle_field(b, field) {
                            panic!(
                                "{name:?}: {field} differs between {} and {}",
                                first_path.display(),
                                path.display()
                            );
                        }
                    }
                }
                continue;
            }
            let ident = const_name(name);
            if constants.get(&ident).is_some_and(|other| *other != oid) {
                panic!(
                    "constant name collision: {ident} ({name:?} in {})",
                    path.display()
                );
            }
            constants.insert(ident.clone(), oid.clone());
            if !header_written {
                let _ = write!(
                    ids,
                    "\n// ----- {} ({})\n",
                    str_field(c, "set_name"),
                    str_field(c, "set").to_uppercase()
                );
                header_written = true;
            }
            // A card with faces: each face's cost ("{1}{W} // {3}{G}{W}{W}").
            let face_cost = |c: &Value| match str_field(c, "mana_cost") {
                "" => "no cost".to_string(),
                cost => cost.to_string(),
            };
            let cost = match c["card_faces"].as_array() {
                Some(faces) if c["mana_cost"].is_null() => {
                    faces.iter().map(face_cost).collect::<Vec<_>>().join(" // ")
                }
                _ => face_cost(c),
            };
            let _ = writeln!(
                ids,
                "/// {name} ({cost}, {})\n\
                 pub const {ident}: OracleId = OracleId::from_static({oid:?});",
                str_field(c, "type_line")
            );
            seen.insert(oid, (ident, c.clone(), path.clone()));
        }
        let mut by_number: Vec<&Value> = cards.iter().collect();
        by_number.sort_by_key(|c| collector_order(str_field(c, "collector_number")));
        sets.push(SetData {
            code: str_field(&cards[0], "set").to_string(),
            name: str_field(&cards[0], "set_name").to_string(),
            entries: by_number
                .into_iter()
                .map(|c| {
                    let oid = str_field(c, "oracle_id");
                    (
                        str_field(c, "collector_number").to_string(),
                        seen[oid].0.clone(),
                        oid.to_string(),
                    )
                })
                .collect(),
        });
    }
    // A card with several faces goes under its full name and each face's.
    let mut names: Vec<(String, String)> = seen
        .iter()
        .flat_map(|(oid, (_, c, _))| {
            let name = str_field(c, "name");
            let faces = name.split(" // ").filter(move |_| name.contains(" // "));
            std::iter::once(name)
                .chain(faces)
                .map(|n| (n.to_string(), oid.clone()))
        })
        .collect();
    names.sort();
    let cards = seen
        .into_iter()
        .map(|(oid, (ident, c, _))| (oid, (ident, c)))
        .collect();
    Tables {
        ids,
        sets,
        constants,
        cards,
        names,
    }
}

/// `text` without its parenthesized reminder text.
fn without_reminder_text(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0u32;
    for ch in text.chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out
}

/// The tokens in the data (`data/tokens/*.json`).
pub struct TokenTables {
    /// Oracle id -> its first entry and that entry's file, by oracle id.
    pub tokens: BTreeMap<String, (Value, PathBuf)>,
    /// Oracle id -> its constant (see [`token_names`]).
    pub names: BTreeMap<String, String>,
    /// Every token printing: (card set, token set, collector number, oracle
    /// id), by card set then collector number.
    pub printings: Vec<(String, String, String, String)>,
}

/// The token tables of the token data files in `dir` (`data/tokens/`). A
/// token printed in several token sets is one token, with all its
/// printings; its oracle characteristics must agree between them.
pub fn token_tables(dir: &Path) -> TokenTables {
    // oracle id -> (first entry, file), in oracle-id order
    let mut seen: BTreeMap<String, (Value, PathBuf)> = BTreeMap::new();
    // (card set, token set, collector number, oracle id)
    let mut printings: Vec<(String, String, String, String)> = vec![];
    for (path, tokens) in json_files(dir) {
        let card_set = path.file_stem().unwrap().to_str().unwrap().to_string();
        let mut by_number: Vec<&Value> = tokens.iter().collect();
        by_number.sort_by_key(|c| collector_order(str_field(c, "collector_number")));
        for c in by_number {
            let oid = str_field(c, "oracle_id").to_string();
            if let Some((first, first_path)) = seen.get(&oid) {
                for field in ["name", "type_line", "oracle_text", "power", "toughness"] {
                    // Reminder text is laid out differently in different sets.
                    let differs = if field == "oracle_text" {
                        let rules = |c| {
                            let text = without_reminder_text(str_field(c, field));
                            text.split_whitespace()
                                .map(str::to_string)
                                .collect::<Vec<_>>()
                        };
                        rules(first) != rules(c)
                    } else {
                        oracle_field(first, field) != oracle_field(c, field)
                    };
                    if differs {
                        panic!(
                            "token {:?}: {field} differs between {} and {}",
                            str_field(c, "name"),
                            first_path.display(),
                            path.display()
                        );
                    }
                }
            } else {
                seen.insert(oid.clone(), (c.clone(), path.clone()));
            }
            // The back face of a double-faced token has no image of its own
            // at its set and number, so it isn't a printing to show; each
            // half of a flip pair of tokens (the Roles) is printed on the
            // same card, which shows both.
            if c["face"].as_u64().unwrap_or(0) == 0 || str_field(c, "layout") == "flip" {
                printings.push((
                    card_set.clone(),
                    str_field(c, "set").to_string(),
                    str_field(c, "collector_number").to_string(),
                    oid,
                ));
            }
        }
    }
    let names = token_names(&seen);
    TokenTables {
        tokens: seen,
        names,
        printings,
    }
}

/// The constant for each token (oracle id -> name). A token whose name no
/// other token has is named like a card (TREASURE). Tokens sharing a name
/// add their power/toughness (`*` as X) and colors in WUBRG order, or
/// COLORLESS (CAT_1_1_WHITE, CAT_2_2_WHITE). Those that still share one:
/// the one with no rules text and no card type but Creature keeps that
/// name, the others add their other card types and the first four words of
/// their rules text without reminder text (BEAST_4_4_GREEN,
/// BEAST_4_4_GREEN_TRAMPLE; ZOMBIE_2_2_BLACK_ENCHANTMENT). The build fails
/// if that still isn't unique.
fn token_names(tokens: &BTreeMap<String, (Value, PathBuf)>) -> BTreeMap<String, String> {
    const COLORS: [(&str, &str); 5] = [
        ("W", "White"),
        ("U", "Blue"),
        ("B", "Black"),
        ("R", "Red"),
        ("G", "Green"),
    ];
    let with_stats = |c: &Value| {
        let mut words = vec![str_field(c, "name").to_string()];
        if let (Some(p), Some(t)) = (c["power"].as_str(), c["toughness"].as_str()) {
            words.push(p.replace('*', "X"));
            words.push(t.replace('*', "X"));
        }
        let colors: Vec<&str> = c["colors"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let named: Vec<&str> = COLORS
            .iter()
            .filter(|(sym, _)| colors.contains(sym))
            .map(|(_, word)| *word)
            .collect();
        if named.is_empty() {
            words.push("Colorless".into());
        } else {
            words.extend(named.iter().map(|w| w.to_string()));
        }
        const_name(&words.join(" "))
    };
    let with_text = |c: &Value| {
        let types = str_field(c, "type_line").split(" — ").next().unwrap_or("");
        let mut words: Vec<String> = types
            .split(' ')
            .filter(|t| !["Token", "Creature", "Legendary", ""].contains(t))
            .map(const_name)
            .collect();
        // The rules text without reminder text.
        let mut text = String::new();
        let mut depth = 0;
        for ch in str_field(c, "oracle_text").chars() {
            match ch {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ if depth == 0 => text.push(ch),
                _ => {}
            }
        }
        words.extend(
            const_name(&text)
                .split('_')
                .filter(|w| !w.is_empty())
                .take(4)
                .map(str::to_string),
        );
        words
    };
    fn group<'a>(
        tokens: &BTreeMap<String, (Value, PathBuf)>,
        oids: Vec<&'a String>,
        key: &dyn Fn(&Value) -> String,
    ) -> BTreeMap<String, Vec<&'a String>> {
        let mut groups: BTreeMap<String, Vec<&'a String>> = BTreeMap::new();
        for oid in oids {
            groups.entry(key(&tokens[oid].0)).or_default().push(oid);
        }
        groups
    }
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    let all: Vec<&String> = tokens.keys().collect();
    for (name, oids) in group(tokens, all, &|c| const_name(str_field(c, "name"))) {
        if oids.len() == 1 {
            names.insert(oids[0].clone(), name);
            continue;
        }
        for (name, oids) in group(tokens, oids, &with_stats) {
            if oids.len() == 1 {
                names.insert(oids[0].clone(), name);
                continue;
            }
            for oid in oids {
                let extra = with_text(&tokens[oid].0);
                let ident = std::iter::once(name.clone())
                    .chain(extra)
                    .collect::<Vec<_>>();
                names.insert(oid.clone(), ident.join("_"));
            }
        }
    }
    let mut owners: BTreeMap<&String, &String> = BTreeMap::new();
    for (oid, ident) in &names {
        if let Some(other) = owners.insert(ident, oid) {
            panic!("token constant name collision: {ident} ({other} and {oid})");
        }
    }
    names
}

/// A collector number's sort key: its digits as a number, then the text.
pub fn collector_order(number: &str) -> (u64, String) {
    let digits: String = number.chars().filter(char::is_ascii_digit).collect();
    (digits.parse().unwrap_or(0), number.to_string())
}

/// The set index (`data/index.json`, `fetch_cards.py --index`).
#[derive(Default)]
pub struct SetIndex {
    /// Every set it lists, by code.
    pub sets: BTreeMap<String, IndexedSet>,
}

/// A set in the set index.
pub struct IndexedSet {
    /// Its name.
    pub name: String,
    /// Its release date (`2024-11-15`).
    pub released: String,
    /// The oracle ids of the cards it prints, for an in-scope set (core,
    /// expansion, masters, draft_innovation); `None` for the others, which
    /// the index lists without cards.
    pub cards: Option<Vec<String>>,
}

/// The set index at `path`; empty if there's none.
pub fn set_index(path: &Path) -> SetIndex {
    let Ok(text) = std::fs::read_to_string(path) else {
        return SetIndex::default();
    };
    let index: Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let ids: Vec<&str> = index["cards"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| c[0].as_str().unwrap_or_default())
        .collect();
    let sets = index["sets"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| {
            let cards = s["cards"].as_array().map(|cards| {
                cards
                    .iter()
                    .map(|c| ids[c[1].as_u64().unwrap() as usize].to_string())
                    .collect()
            });
            (
                str_field(s, "code").to_string(),
                IndexedSet {
                    name: str_field(s, "name").to_string(),
                    released: str_field(s, "released").to_string(),
                    cards,
                },
            )
        })
        .collect();
    SetIndex { sets }
}

/// Every card's home set, oracle id -> set code, for every card in the
/// data: the earliest-released in-scope set (core, expansion, masters,
/// draft_innovation) that prints it, by the set index; for a card no
/// in-scope set prints (a card only a commander or other product has), the
/// earliest-released set in the data that prints it. Sets released the
/// same day go by set code; a set the index doesn't list (fetched after the
/// index was) counts as released after every set it lists.
///
/// The home set is where a new card's file goes in the card store: the
/// shard `crates/cards/sets/<home>/`. A file stays where it was placed:
/// the rule decides only where a card's file is first written.
pub fn home_sets(index: &SetIndex, tables: &Tables) -> BTreeMap<String, String> {
    let released = |code: &str| -> (String, String) {
        let date = index
            .sets
            .get(code)
            .map(|s| s.released.clone())
            .unwrap_or_else(|| "9999-99-99".into());
        (date, code.to_string())
    };
    let mut homes: BTreeMap<String, (String, String)> = BTreeMap::new();
    let consider = |homes: &mut BTreeMap<String, (String, String)>, oid: &str, code: &str| {
        if !tables.cards.contains_key(oid) {
            return;
        }
        let key = released(code);
        if homes.get(oid).is_none_or(|best| key < *best) {
            homes.insert(oid.to_string(), key);
        }
    };
    for (code, set) in &index.sets {
        for oid in set.cards.iter().flatten() {
            consider(&mut homes, oid, code);
        }
    }
    // The cards no in-scope set prints: their sets in the data.
    let in_scope: BTreeSet<String> = homes.keys().cloned().collect();
    for set in &tables.sets {
        for (_, _, oid) in &set.entries {
            if !in_scope.contains(oid) {
                consider(&mut homes, oid, &set.code);
            }
        }
    }
    homes
        .into_iter()
        .map(|(oid, (_, code))| (oid, code))
        .collect()
}
