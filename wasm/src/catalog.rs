//! The cards, as data (`build.rs` serializes them on the host with
//! `mtg-engine-cards`). [`install`] hands the registry lookups over them
//! (`registry::install`) as the module starts.
//!
//! What every build embeds: the tokens' definitions, the sets, the language
//! packs' own words. The cards come in a **card file** ([`load`]): every
//! implemented card's definition, the sets' manifests and the cards' display
//! data, as one text. A build with the `every-card` feature embeds the file
//! with every card and loads it as it starts; one without it starts with no
//! card, and its client loads that file, or one cut down to what a game
//! needs ([`file_for`], made by an engine that has every card).
//!
//! An engine with only some of the cards never answers as if the others
//! didn't exist: a lookup it can't settle is noted, and the call it was made
//! in answers with what's missing instead ([`take_missing`]).
//!
//! The card file is a line of JSON, the header (`Header`), then the texts
//! its lengths cut up, in its order. A card's definition is parsed on its
//! first lookup, once.

use mtg_engine::card::{CardDefinition, OracleId, Printing};
use mtg_engine::registry::{self, Blocked, CompiledCards, Excluded, Exclusion};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Mutex, OnceLock, PoisonError, RwLock};

/// Several JSON files in one text: each key (an oracle id) with the byte
/// range of its file, by key.
pub struct Packed {
    pub text: &'static str,
    pub index: &'static [(&'static str, usize, usize)],
}

impl Packed {
    /// The file with this key.
    pub fn get(&self, key: &str) -> Option<&'static str> {
        let i = self
            .index
            .binary_search_by(|(k, _, _)| (*k).cmp(key))
            .ok()?;
        let (_, start, end) = self.index[i];
        Some(&self.text[start..end])
    }
}

include!(concat!(env!("OUT_DIR"), "/cards_data.rs"));

#[cfg(feature = "every-card")]
static EVERY_CARD: &str = include_str!(concat!(env!("OUT_DIR"), "/cards.txt"));

/// The first line of a card file. Every list of `[key, length]` cuts the
/// text after it, one after the other.
#[derive(Serialize, Deserialize)]
struct Header {
    /// It has every card there is.
    complete: bool,
    /// Each card's definition, by oracle id, in that order.
    defs: Vec<(String, usize)>,
    /// Each set's manifest, by set code; in a file with some of the cards,
    /// only their entries.
    manifests: Vec<(String, usize)>,
    /// Each card's display data, by oracle id (cards that aren't
    /// implemented too, in a complete file).
    display: Vec<(String, usize)>,
    /// The cards' names, in `defs`' order.
    index: Vec<String>,
    /// Every name a card goes by, its faces' too, with its oracle id
    /// (`cards::names`), by name.
    names: Vec<(String, String)>,
}

/// A loaded card file.
struct Cards {
    complete: bool,
    /// Each card, by oracle id.
    defs: BTreeMap<String, Card>,
    manifests: BTreeMap<String, &'static str>,
    display: BTreeMap<String, &'static str>,
    names: Vec<(String, String)>,
}

struct Card {
    json: &'static str,
    name: String,
    /// Filled when the card is first needed.
    built: OnceLock<CardDefinition>,
}

impl Card {
    fn built(&self) -> &CardDefinition {
        self.built.get_or_init(|| {
            serde_json::from_str(self.json).unwrap_or_else(|e| panic!("card {}: {e}", self.name))
        })
    }
}

impl Cards {
    fn read(file: &'static str) -> Result<Cards, String> {
        let (header, text) = file.split_once('\n').ok_or("a card file has a header")?;
        let header: Header =
            serde_json::from_str(header).map_err(|e| format!("a card file's header: {e}"))?;
        let mut rest = text;
        let mut cut =
            |parts: Vec<(String, usize)>| -> Result<BTreeMap<String, &'static str>, String> {
                parts
                    .into_iter()
                    .map(|(key, length)| {
                        let (part, after) = rest
                            .split_at_checked(length)
                            .ok_or("a card file cut short")?;
                        rest = after;
                        Ok((key, part))
                    })
                    .collect()
            };
        let defs = cut(header.defs)?;
        if defs.len() != header.index.len() {
            return Err("a card file names each of its cards".into());
        }
        Ok(Cards {
            complete: header.complete,
            defs: defs
                .into_iter()
                .zip(header.index)
                .map(|((id, json), name)| {
                    let built = OnceLock::new();
                    (id, Card { json, name, built })
                })
                .collect(),
            manifests: cut(header.manifests)?,
            display: cut(header.display)?,
            names: header.names,
        })
    }
}

/// The card files loaded, the last one first; a complete one is alone.
static LOADED: RwLock<Vec<&'static Cards>> = RwLock::new(Vec::new());

fn loaded() -> Vec<&'static Cards> {
    LOADED
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Loads a card file, beside those already loaded. A complete one is all
/// there is to load.
pub fn load(file: impl Into<std::borrow::Cow<'static, str>>) -> Result<(), String> {
    if complete() {
        return Ok(());
    }
    let file: &'static str = match file.into() {
        std::borrow::Cow::Borrowed(text) => text,
        std::borrow::Cow::Owned(text) => String::leak(text),
    };
    let cards: &'static Cards = Box::leak(Box::new(Cards::read(file)?));
    let mut loaded = LOADED.write().unwrap_or_else(PoisonError::into_inner);
    if cards.complete {
        loaded.clear();
    }
    loaded.insert(0, cards);
    Ok(())
}

/// Whether every card is loaded.
pub fn complete() -> bool {
    loaded().first().is_some_and(|c| c.complete)
}

/// The oracle ids looked up in vain since the last [`take_missing`], while
/// only some cards are loaded; `*` for a question about every card.
static MISSING: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

fn note_missing(what: &str) {
    if !complete() {
        let mut missing = MISSING.lock().unwrap_or_else(PoisonError::into_inner);
        missing.insert(what.into());
    }
}

/// What [`MISSING`] has, which is then empty.
pub fn take_missing() -> Vec<String> {
    let mut missing = MISSING.lock().unwrap_or_else(PoisonError::into_inner);
    std::mem::take(&mut *missing).into_iter().collect()
}

fn find(id: &str) -> Option<&'static Card> {
    loaded().into_iter().find_map(|c| c.defs.get(id))
}

fn card(id: &OracleId) -> Option<&'static CardDefinition> {
    let found = find(id.as_str());
    if found.is_none() && TOKENS.get(id.as_str()).is_none() {
        note_missing(id.as_str());
    }
    found.map(Card::built)
}

fn named(name: &str) -> Vec<&'static CardDefinition> {
    note_missing("*");
    let ids: BTreeSet<&str> = loaded()
        .into_iter()
        .flat_map(|c| {
            let start = c.names.partition_point(|(n, _)| n.as_str() < name);
            c.names[start..].iter().take_while(|(n, _)| n == name)
        })
        .map(|(_, id)| id.as_str())
        .collect();
    ids.into_iter().filter_map(find).map(Card::built).collect()
}

/// Every loaded card, by oracle id.
fn cards() -> BTreeMap<&'static str, &'static Card> {
    let all = loaded().into_iter().rev().flat_map(|c| &c.defs);
    all.map(|(id, card)| (id.as_str(), card)).collect()
}

fn all() -> Vec<&'static CardDefinition> {
    note_missing("*");
    cards().into_values().map(Card::built).collect()
}

fn token(id: &OracleId) -> Option<CardDefinition> {
    let json = TOKENS.get(id.as_str())?;
    Some(serde_json::from_str(json).unwrap_or_else(|e| panic!("embedded token {id}: {e}")))
}

/// A set's manifest as `set_manifest` gives it.
#[derive(Serialize, Deserialize)]
struct Manifest {
    code: String,
    name: String,
    /// [collector number, oracle id, status, reason?]
    entries: Vec<Vec<String>>,
}

impl Manifest {
    fn read(json: &str) -> Manifest {
        serde_json::from_str(json).expect("a set's manifest")
    }
}

/// The card's printing in `set`: its first entry in the set's manifest.
fn printing_in(id: &OracleId, set: &str) -> Option<Printing> {
    let entry = loaded()
        .into_iter()
        .filter_map(|c| c.manifests.get(set))
        .flat_map(|json| Manifest::read(json).entries)
        .find(|e| e.get(1).map(String::as_str) == Some(id.as_str()))?;
    Some(Printing {
        set: set.to_string(),
        collector_number: entry.into_iter().next()?,
    })
}

/// A set's manifest: with only some cards loaded, their entries.
pub fn manifest(code: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Set {
        code: String,
        name: String,
    }
    let loaded = loaded();
    if let Some(all) = loaded.first().filter(|c| c.complete) {
        return all.manifests.get(code).map(|json| json.to_string());
    }
    let sets: Vec<Set> = serde_json::from_str(SETS).expect("the sets");
    let Set { code, name } = sets.into_iter().find(|s| s.code == code)?;
    let mut entries: Vec<Vec<String>> = vec![];
    for json in loaded.into_iter().filter_map(|c| c.manifests.get(&code)) {
        for entry in Manifest::read(json).entries {
            if !entries.contains(&entry) {
                entries.push(entry);
            }
        }
    }
    let manifest = Manifest {
        code,
        name,
        entries,
    };
    Some(serde_json::to_string(&manifest).expect("a manifest serializes"))
}

/// `{ "<oracle id>": "<name>" }` for every loaded card, in oracle-id order
/// (the index `cards::export` writes).
pub fn index() -> String {
    let index: BTreeMap<&str, &str> = cards()
        .into_iter()
        .map(|(id, card)| (id, card.name.as_str()))
        .collect();
    serde_json::to_string(&index).expect("the index serializes")
}

/// The display data (`cards::display_json`): the loaded cards', and every
/// token's and set's.
pub fn display() -> String {
    let mut cards = BTreeMap::new();
    for file in loaded().into_iter().rev() {
        cards.extend(&file.display);
    }
    let mut text = String::from("{\"cards\":{");
    for (i, (id, card)) in cards.into_iter().enumerate() {
        text.push_str(if i > 0 { ",\"" } else { "\"" });
        text.push_str(id);
        text.push_str("\":");
        text.push_str(card);
    }
    text.push_str("},");
    text.push_str(&DISPLAY[1..]);
    text
}

/// The loaded cards as the registry's card source.
static SOURCE: CompiledCards = CompiledCards {
    card,
    named,
    all,
    blocked: || BLOCKED,
    excluded: || EXCLUDED,
    complete,
    token,
    printing_in,
    oracle_text,
};

/// A card's or token's Oracle text, from the display data.
fn oracle_text(id: &OracleId) -> Option<&'static str> {
    static TEXTS: Mutex<BTreeMap<String, &'static str>> = Mutex::new(BTreeMap::new());
    static TOKEN_TEXTS: OnceLock<HashMap<String, String>> = OnceLock::new();
    #[derive(Deserialize)]
    struct Shown {
        text: String,
    }
    let mut texts = TEXTS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(text) = texts.get(id.as_str()) {
        return Some(text);
    }
    let shown = loaded()
        .into_iter()
        .find_map(|c| c.display.get(id.as_str()));
    let Some(json) = shown else {
        return TOKEN_TEXTS
            .get_or_init(|| registry::oracle_texts_in_display_data(DISPLAY))
            .get(id.as_str())
            .map(String::as_str);
    };
    let text = String::leak(serde_json::from_str::<Shown>(json).ok()?.text);
    texts.insert(id.to_string(), text);
    Some(text)
}

/// Makes the loaded cards the registry's, and loads those this build embeds
/// (once; later calls do nothing).
pub fn install() {
    if registry::install(&SOURCE) {
        #[cfg(feature = "every-card")]
        load(EVERY_CARD).expect("the embedded cards");
    }
}

/// The card file with every card, if they're embedded.
pub fn every_card() -> Option<&'static str> {
    #[cfg(feature = "every-card")]
    return Some(EVERY_CARD);
    #[cfg(not(feature = "every-card"))]
    None
}

/// The card file with these cards alone (tokens and unknown ids are
/// skipped). Only an engine with every card can make it.
pub fn file_for(ids: &BTreeSet<String>) -> Result<String, String> {
    let loaded = loaded();
    let Some(all) = loaded.first().filter(|c| c.complete) else {
        return Err("only some cards are loaded".into());
    };
    let mut text = String::new();
    let mut lengths = |key: &str, part: &str| {
        text.push_str(part);
        (key.to_string(), part.len())
    };
    let mut index = vec![];
    let mut defs = vec![];
    for id in ids {
        if let Some(card) = all.defs.get(id) {
            defs.push(lengths(id, card.json));
            index.push(card.name.clone());
        }
    }
    let mut manifests = vec![];
    for (code, json) in &all.manifests {
        if !ids.iter().any(|id| json.contains(id.as_str())) {
            continue;
        }
        let mut manifest = Manifest::read(json);
        manifest.entries.retain(|e| ids.contains(&e[1]));
        let json = serde_json::to_string(&manifest).expect("a manifest serializes");
        manifests.push(lengths(code, &json));
    }
    let shown = ids.iter().filter_map(|id| Some((id, all.display.get(id)?)));
    let display = shown.map(|(id, json)| lengths(id, json)).collect();
    let names = all.names.iter().filter(|(_, id)| ids.contains(id));
    let header = Header {
        complete: false,
        defs,
        manifests,
        display,
        index,
        names: names.cloned().collect(),
    };
    let header = serde_json::to_string(&header).expect("a header serializes");
    Ok(format!("{header}\n{text}"))
}

/// The languages embedded besides English (features `lang-<tag>`), by tag.
pub fn languages() -> Vec<&'static str> {
    LANGUAGES.iter().map(|(tag, _)| *tag).collect()
}

/// The cards' words in the languages of this build, by tag, as loaded.
static LOADED_WORDS: RwLock<BTreeMap<String, &'static str>> = RwLock::new(BTreeMap::new());

/// The cards' words in embedded language `tag` (`CardText`), if this build
/// embeds them or they've been loaded.
pub fn words(tag: &str) -> Option<&'static str> {
    let loaded = LOADED_WORDS.read().unwrap_or_else(PoisonError::into_inner);
    let embedded = || {
        WORDS
            .iter()
            .find(|(t, _)| *t == tag)
            .map(|(_, words)| *words)
    };
    loaded.get(tag).copied().or_else(embedded)
}

/// Loads the cards' words in embedded language `tag`.
pub fn load_words(tag: &str, words: String) {
    let mut loaded = LOADED_WORDS.write().unwrap_or_else(PoisonError::into_inner);
    loaded.insert(tag.into(), String::leak(words));
}

/// Why [`language`] has no answer.
pub enum NoLanguage {
    /// This build doesn't embed it.
    Unknown,
    /// Its cards' words aren't loaded ([`load_words`]).
    NeedsWords,
    Broken(String),
}

/// Embedded language `tag`, loaded (English for "en").
pub fn language(tag: &str) -> Result<mtg_engine::i18n::Language, NoLanguage> {
    use mtg_engine::i18n::Language;
    if tag == "en" {
        return Ok(Language::english());
    }
    let (_, catalog) = LANGUAGES
        .iter()
        .find(|(t, _)| *t == tag)
        .ok_or(NoLanguage::Unknown)?;
    let words = words(tag).ok_or(NoLanguage::NeedsWords)?;
    Language::load(tag, catalog)
        .map_err(|e| e.join("; "))
        .and_then(|l| l.with_cards(words))
        .map_err(NoLanguage::Broken)
}
