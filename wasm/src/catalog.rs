//! The cards, embedded as data (`build.rs` serializes them on the host with
//! `mtg-engine-cards`): every implemented card's and token's definition,
//! the sets' manifests, the index and the display data. [`install`] hands
//! the registry lookups over them (`registry::install`) as the module
//! starts, so the engine knows every card without the client loading
//! anything; a card's definition is parsed on its first lookup, once.

use mtg_engine::card::{CardDefinition, OracleId, Printing};
use mtg_engine::registry::{self, Blocked, CompiledCards, Excluded, Exclusion};
use std::sync::OnceLock;

/// Several JSON files in one text: each key (oracle id or set code) with the
/// byte range of its file, by key.
pub struct Packed {
    pub text: &'static str,
    pub index: &'static [(&'static str, usize, usize)],
}

impl Packed {
    /// The position of `key` in the index.
    fn position(&self, key: &str) -> Option<usize> {
        self.index.binary_search_by(|(k, _, _)| (*k).cmp(key)).ok()
    }

    /// The file at position `i`.
    fn at(&self, i: usize) -> &'static str {
        let (_, start, end) = self.index[i];
        &self.text[start..end]
    }

    /// The file with this key.
    pub fn get(&self, key: &str) -> Option<&'static str> {
        self.position(key).map(|i| self.at(i))
    }
}

include!(concat!(env!("OUT_DIR"), "/cards_data.rs"));

/// One slot per card, filled when the card is first needed.
fn slots() -> &'static [OnceLock<CardDefinition>] {
    static SLOTS: OnceLock<Vec<OnceLock<CardDefinition>>> = OnceLock::new();
    SLOTS.get_or_init(|| CARDS.index.iter().map(|_| OnceLock::new()).collect())
}

/// Card `i`, parsed on first use.
fn built(i: usize) -> &'static CardDefinition {
    slots()[i].get_or_init(|| {
        serde_json::from_str(CARDS.at(i)).unwrap_or_else(|e| {
            panic!("embedded card {}: {e}", CARDS.index[i].0);
        })
    })
}

fn card(id: &OracleId) -> Option<&'static CardDefinition> {
    CARDS.position(id.as_str()).map(built)
}

fn named(name: &str) -> Vec<&'static CardDefinition> {
    let start = NAMES.partition_point(|(n, _)| *n < name);
    NAMES[start..]
        .iter()
        .take_while(|(n, _)| *n == name)
        .map(|(_, i)| built(*i as usize))
        .collect()
}

fn all() -> Vec<&'static CardDefinition> {
    (0..CARDS.index.len()).map(built).collect()
}

fn token(id: &OracleId) -> Option<CardDefinition> {
    let json = TOKENS.get(id.as_str())?;
    Some(serde_json::from_str(json).unwrap_or_else(|e| panic!("embedded token {id}: {e}")))
}

/// A set's manifest as `set_manifest` gives it, for its entries.
#[derive(serde::Deserialize)]
struct Manifest {
    /// [collector number, oracle id, status, reason?]
    entries: Vec<Vec<String>>,
}

/// The card's printing in `set`: its first entry in the set's manifest.
fn printing_in(id: &OracleId, set: &str) -> Option<Printing> {
    let manifest: Manifest = serde_json::from_str(MANIFESTS.get(set)?).ok()?;
    let entry = manifest
        .entries
        .into_iter()
        .find(|e| e.get(1).map(String::as_str) == Some(id.as_str()))?;
    Some(Printing {
        set: set.to_string(),
        collector_number: entry.into_iter().next()?,
    })
}

/// `{ "<oracle id>": "<name>" }` for every implemented card, in oracle-id
/// order (the index `cards::export` writes).
pub fn index() -> String {
    let index: serde_json::Map<String, serde_json::Value> = CARDS
        .index
        .iter()
        .zip(CARD_NAMES)
        .map(|((id, _, _), name)| (id.to_string(), (*name).into()))
        .collect();
    serde_json::to_string(&index).expect("the index serializes")
}

/// The embedded cards as the registry's card source.
static EMBEDDED: CompiledCards = CompiledCards {
    card,
    named,
    all,
    blocked: || BLOCKED,
    excluded: || EXCLUDED,
    token,
    printing_in,
    oracle_text,
};

/// A card's or token's Oracle text, from the display data (parsed once).
fn oracle_text(id: &OracleId) -> Option<&'static str> {
    static TEXTS: OnceLock<std::collections::HashMap<String, String>> = OnceLock::new();
    TEXTS
        .get_or_init(|| registry::oracle_texts_in_display_data(DISPLAY))
        .get(id.as_str())
        .map(String::as_str)
}

/// Makes the embedded cards the registry's (once; later calls do nothing).
pub fn install() {
    registry::install(&EMBEDDED);
}

/// The languages embedded besides English (features `lang-<tag>`), by tag.
pub fn languages() -> Vec<&'static str> {
    LANGUAGE_PACKS.iter().map(|(tag, _, _)| *tag).collect()
}

/// Embedded language `tag`, loaded (English for "en"); `None` unless this
/// build embeds it.
pub fn language(tag: &str) -> Option<Result<mtg_engine::i18n::Language, String>> {
    use mtg_engine::i18n::Language;
    if tag == "en" {
        return Some(Ok(Language::english()));
    }
    let (_, catalog, cards) = LANGUAGE_PACKS.iter().find(|(t, _, _)| *t == tag)?;
    Some(
        Language::load(tag, catalog)
            .map_err(|e| e.join("; "))
            .and_then(|l| l.with_cards(cards)),
    )
}
