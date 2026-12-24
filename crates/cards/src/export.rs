//! The cards as data, for an engine without the compiled cards (the wasm
//! build, on `mtg-engine-core` alone, embeds them: `wasm/build.rs`) and for
//! tools: [`files`] is every file `cargo run --example export_cards` writes,
//! by path.
//!
//! - `defs/<oracle id>.json`: each implemented card's `CardDefinition`,
//!   once, however many sets print it;
//! - `index.json`: `{ "<oracle id>": "<name>" }` for every implemented
//!   card, in oracle-id order;
//! - `sets/<code>.json`: a set's manifest, `{ "code", "name", "entries":
//!   [[collector number, oracle id, status, reason?], ...] }` in
//!   collector-number order, status `implemented`, `blocked` (reason: what
//!   it needs), `excluded` (reason: why) or `missing`;
//! - `sets.json`: every set, `[{ "code", "name", "released", "size",
//!   "cards", "implemented", "blocked", "excluded" }]` by set code
//!   (`released`: its release date, "" when unknown; `size`: how many cards
//!   the whole set has, null when unknown; `cards`: how many the data has);
//! - `tokens/<token oracle id>.json`: each token's `CardDefinition`
//!   ([`crate::tokens`]), and `tokens.json`: `{ "<token oracle id>":
//!   "<name>" }` for every token, for tools that put a token in a position;
//! - `display.json`: what a client shows of every card and token in the
//!   data ([`crate::display_json`]).
//!
//! [`language_files`] are the language packs this build has (features
//! `lang-<tag>`): `languages/<tag>.ftl` (the engine's words, Fluent) and
//! `languages/<tag>.json` (the cards' words, `i18n::CardText`), which a
//! client loads into the engine (the wasm build's `load_language`).
//!
//! The output is deterministic: the same cards give the same bytes.

use crate::Status;
use serde_json::json;
use std::collections::BTreeMap;

/// Every file of the cards as data, path (relative, `/`-separated) →
/// contents (each ends with a newline but `display.json`). Builds every
/// card.
pub fn files() -> BTreeMap<String, String> {
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let mut index: BTreeMap<String, String> = BTreeMap::new();
    for card in crate::compiled_cards() {
        let id = card
            .oracle_id
            .as_ref()
            .expect("a compiled card has an oracle id")
            .to_string();
        let json = serde_json::to_string(&card).expect("card definitions serialize");
        files.insert(format!("defs/{id}.json"), json + "\n");
        index.insert(id, card.name.clone());
    }
    files.insert(
        "index.json".into(),
        serde_json::to_string(&index).expect("the index serializes") + "\n",
    );
    let mut sets = vec![];
    for set in crate::sets() {
        let mut counts = [0; 3];
        let entries: Vec<_> = set
            .entries
            .iter()
            .map(|e| {
                let (status, reason) = match e.status {
                    Status::Implemented => ("implemented", None),
                    Status::Blocked(needs) => ("blocked", Some(needs.join("; "))),
                    Status::Excluded(reason) => ("excluded", Some(reason.describe().to_string())),
                    Status::Missing => ("missing", None),
                };
                match e.status {
                    Status::Implemented => counts[0] += 1,
                    Status::Blocked(_) => counts[1] += 1,
                    Status::Excluded(_) => counts[2] += 1,
                    Status::Missing => {}
                }
                match reason {
                    Some(r) => json!([e.number, e.card.as_str(), status, r]),
                    None => json!([e.number, e.card.as_str(), status]),
                }
            })
            .collect();
        let manifest = json!({ "code": set.code, "name": set.name, "entries": entries });
        files.insert(
            format!("sets/{}.json", set.code),
            serde_json::to_string(&manifest).unwrap() + "\n",
        );
        sets.push(json!({
            "code": set.code,
            "name": set.name,
            "released": set.released,
            "size": set.size,
            "cards": set.entries.len(),
            "implemented": counts[0],
            "blocked": counts[1],
            "excluded": counts[2],
        }));
    }
    files.insert(
        "sets.json".into(),
        serde_json::to_string(&sets).unwrap() + "\n",
    );
    let mut token_index: BTreeMap<String, String> = BTreeMap::new();
    for token in crate::tokens::all() {
        let id = token
            .oracle_id
            .as_ref()
            .expect("a defined token has an oracle id")
            .to_string();
        let json = serde_json::to_string(&token).expect("token definitions serialize");
        files.insert(format!("tokens/{id}.json"), json + "\n");
        token_index.insert(id, token.name.clone());
    }
    files.insert(
        "tokens.json".into(),
        serde_json::to_string(&token_index).unwrap() + "\n",
    );
    files.insert("display.json".into(), crate::display_json().to_string());
    files
}

/// The language packs of this build as files, path → contents:
/// `languages/<tag>.ftl` and `languages/<tag>.json` for each language
/// besides English (`crate::languages`).
pub fn language_files() -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    for tag in crate::languages() {
        let (catalog, cards) = crate::language_pack(tag).expect("a language of this build");
        files.insert(format!("languages/{tag}.ftl"), catalog.to_string());
        files.insert(format!("languages/{tag}.json"), cards.to_string());
    }
    files
}
