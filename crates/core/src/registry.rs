//! The card registry: every card definition the engine can put into a game,
//! keyed by [`OracleId`]: the card source of setting a game up (decks,
//! `Scenario`, loading a saved state), which fills the game's card table
//! (`crate::card_table`) with the game's cards and what they can bring in.
//! During play the rules read definitions from that table only; what they
//! still ask here is which card names exist (rule 201.4: any card may be
//! named, [`card_name`]; 201.2a: a permanent may have the name of every
//! nonlegendary creature card, [`is_nonlegendary_creature_name`]), and the clients' display data ([`oracle_text`],
//! [`printing_in`]).
//!
//! It has two sources, and lookups consult them in this order:
//!
//! - Compiled cards: the card definitions of `mtg-engine-cards`, which this
//!   crate doesn't depend on (so a card edit recompiles only that crate).
//!   That crate turns on this crate's `linked-cards` feature and supplies
//!   its [`CompiledCards`] at link time, as the function
//!   `__mtg_engine_compiled_cards`: any program that has the cards finds
//!   them, and one that enables the feature without the cards doesn't link.
//!   The `mtg_engine` facade depends on both crates. A build without the
//!   feature (the wasm build, which embeds the cards as data rather than
//!   compiling them) supplies the same lookups at startup with [`install`].
//! - Registered cards: definitions added at runtime with [`register`] (a
//!   card under an oracle id no compiled card has, as in tests).
//!
//! A card the vocabulary can't express exactly yet is [`Blocked`], and a card
//! deliberately left unsupported is [`Excluded`]: either is in no source,
//! and can't be registered.

use crate::ability::Ability;
use crate::card::{CardDefinition, OracleId, Printing};
use crate::effect::ManaProduce;
use crate::mana::Color;
use std::collections::BTreeMap;
use std::sync::RwLock;

/// What the crate with the compiled cards supplies: lookups over its
/// cards, each building only what it needs, once.
pub struct CompiledCards {
    /// The compiled definition of a card.
    pub card: fn(&OracleId) -> Option<&'static CardDefinition>,
    /// The compiled cards with this English name (a card's own, or one of
    /// its faces'), in oracle-id order.
    pub named: fn(&str) -> Vec<&'static CardDefinition>,
    /// Every compiled card, in oracle-id order.
    pub all: fn() -> Vec<&'static CardDefinition>,
    /// Every blocked card.
    pub blocked: fn() -> &'static [Blocked],
    /// Every excluded card.
    pub excluded: fn() -> &'static [Excluded],
    /// Whether it has every card, or for now only some (a client that
    /// loads the cards a game needs): what's worked out from all of them is
    /// kept only then.
    pub complete: fn() -> bool,
    /// A token's definition, by its token oracle id.
    pub token: fn(&OracleId) -> Option<CardDefinition>,
    /// A card's printing in a set (set code), if that set prints it.
    pub printing_in: fn(&OracleId, &str) -> Option<Printing>,
    /// A card's or token's Oracle text, from the card data (display only:
    /// labels such as a modal ability's modes).
    pub oracle_text: fn(&OracleId) -> Option<&'static str>,
}

#[cfg(feature = "linked-cards")]
unsafe extern "Rust" {
    /// Defined by `mtg-engine-cards` (with `#[unsafe(no_mangle)]`).
    safe fn __mtg_engine_compiled_cards() -> &'static CompiledCards;
}

/// The cards of a build without the linked cards, once [`install`]ed.
#[cfg(not(feature = "linked-cards"))]
static INSTALLED: std::sync::OnceLock<&'static CompiledCards> = std::sync::OnceLock::new();

/// Supplies the cards to a build without the linked cards (the
/// `linked-cards` feature off): the wasm build, which embeds them as data
/// and resolves each card from it on its first lookup, installs them as it
/// starts. The one card source of such a build, consulted wherever the
/// linked cards would be; the first call wins, and `false` says cards were
/// installed already (or a build with linked cards ignores them).
pub fn install(cards: &'static CompiledCards) -> bool {
    #[cfg(feature = "linked-cards")]
    {
        let _ = cards;
        false
    }
    #[cfg(not(feature = "linked-cards"))]
    INSTALLED.set(cards).is_ok()
}

/// The compiled cards, if this build has them: linked in, or installed.
fn compiled() -> Option<&'static CompiledCards> {
    #[cfg(feature = "linked-cards")]
    return Some(__mtg_engine_compiled_cards());
    #[cfg(not(feature = "linked-cards"))]
    INSTALLED.get().copied()
}

type Cards = BTreeMap<OracleId, CardDefinition>;

/// Cards registered at runtime, by oracle id.
static REGISTERED: RwLock<Cards> = RwLock::new(BTreeMap::new());

fn registered() -> std::sync::RwLockReadGuard<'static, Cards> {
    REGISTERED.read().unwrap_or_else(|e| e.into_inner())
}

/// Adds card definitions to the registry (replacing earlier registrations
/// of the same oracle ids), for an engine that loads its cards as data.
/// A compiled definition of the same card still wins. `Err` (and nothing
/// registered) if a card has no oracle id or is blocked or excluded.
/// Returns how many
/// cards were registered.
pub fn register(cards: impl IntoIterator<Item = CardDefinition>) -> Result<usize, String> {
    let mut new = Vec::new();
    for card in cards {
        let Some(id) = card.oracle_id.clone() else {
            return Err(format!("{} has no oracle id", card.name));
        };
        if let Some(needs) = blocked_needs(&id) {
            return Err(format!("{} is blocked ({needs})", card.name));
        }
        if let Some(reason) = excluded_reason(&id) {
            return Err(format!("{} is excluded ({})", card.name, reason.describe()));
        }
        new.push((id, card));
    }
    let n = new.len();
    REGISTERED
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .extend(new);
    Ok(n)
}

/// Every card, compiled (building every compiled card) and registered.
fn for_each_card(mut f: impl FnMut(&CardDefinition)) {
    if let Some(compiled) = compiled() {
        (compiled.all)().into_iter().for_each(&mut f);
    }
    registered().values().for_each(f);
}

/// A card that can't be implemented exactly with the engine's vocabulary
/// yet, and so isn't implemented at all: it names the primitive it needs,
/// which a vocabulary pass implements before the card is written. Listed,
/// by oracle id, in `crates/cards/src/blocked.rs`, so it's blocked in every
/// set that prints it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blocked {
    pub card: OracleId,
    /// The missing primitive, with the rule it embodies:
    /// `"<primitive> (rule NNN)"` (for instance, transforming double-faced
    /// cards). Cards waiting on the same primitive use the same text, so
    /// they group together. A card needing several primitives is listed once per
    /// primitive.
    pub needs: &'static str,
}

/// Every blocked card.
pub fn blocked() -> impl Iterator<Item = &'static Blocked> {
    compiled().map(|c| (c.blocked)()).unwrap_or_default().iter()
}

/// What a blocked card needs (its first listed primitive), or `None` if the
/// card isn't blocked.
pub fn blocked_needs(id: &OracleId) -> Option<&'static str> {
    blocked().find(|b| b.card == *id).map(|b| b.needs)
}

/// A card deliberately left unsupported, for a reason that isn't a missing
/// engine piece but a part of the game this engine doesn't play (see
/// [`Exclusion`]). It isn't implemented, and never will be while the
/// reason holds. Keyed by oracle id, so it's excluded in every set that
/// prints it: listed in `crates/cards/src/excluded.rs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Excluded {
    pub card: OracleId,
    pub reason: Exclusion,
}

/// Why a card is [`Excluded`]: one category per part of the game left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Exclusion {
    /// It's played for ante (rule 407), which the engine doesn't play.
    Ante,
    /// It starts a Magic subgame (rule 730).
    Subgame,
}

impl Exclusion {
    /// Every reason, in declaration order.
    pub const ALL: [Exclusion; 2] = [Exclusion::Ante, Exclusion::Subgame];

    /// The reason in words, with its rule, for reports and the frontends.
    pub fn describe(self) -> &'static str {
        match self {
            Exclusion::Ante => "ante (rule 407)",
            Exclusion::Subgame => "subgames (rule 730)",
        }
    }
}

/// Every excluded card.
pub fn excluded() -> impl Iterator<Item = &'static Excluded> {
    compiled()
        .map(|c| (c.excluded)())
        .unwrap_or_default()
        .iter()
}

/// Why a card is excluded, or `None` if it isn't.
pub fn excluded_reason(id: &OracleId) -> Option<Exclusion> {
    excluded().find(|e| e.card == *id).map(|e| e.reason)
}

/// Looks up an implemented card by oracle id.
pub fn card(id: &OracleId) -> Option<CardDefinition> {
    match compiled().and_then(|c| (c.card)(id)) {
        Some(card) => Some(card.clone()),
        None => registered().get(id).cloned(),
    }
}

/// Looks up an implemented card by its English name. A convenience for
/// humans and tests; oracle ids are the real identity.
pub fn card_named(name: &str) -> Option<CardDefinition> {
    let candidates = compiled().map(|c| (c.named)(name)).unwrap_or_default();
    // A card whose own name it is wins over one where it's only a face's or
    // a prepare spell's name ("Reanimate" the card, not Grave Researcher's
    // prepare spell).
    candidates
        .iter()
        .find(|c| c.name == name)
        .or(candidates.first())
        .map(|c| (*c).clone())
        .or_else(|| {
            // Rules 712.16 / 710.5: a double-faced card goes by either
            // face's name, a flip card by either half's.
            registered()
                .values()
                .find(|c| {
                    [c.back_face_definition(), c.bottom_half()]
                        .into_iter()
                        .flatten()
                        .chain([*c])
                        .any(|f| f.name == name)
                })
                .cloned()
        })
}

/// Rule 201.4: the card name a player means by `name` (ignoring case and
/// surrounding spaces), if some card has it. A token's name that isn't
/// also a card's can't be chosen. Rules 723.5 / 716.5 / 721.5 / 201.4f: a
/// preparation card's, an adventurer card's or an omen card's alternative
/// name (its prepare spell's, Adventure's or Omen's) may be chosen too; 712.16: so may the name of either face of
/// a double-faced card, 710.5: the alternative name of a flip card, and 201.4e: the combined back face of a meld pair
/// (its own card here).
pub fn card_name(name: &str) -> Option<String> {
    let name = name.trim();
    let mut found = None;
    for_each_card(|c| {
        if found.is_none() {
            // Rule 709.4a: a split card's names are its halves' (one of
            // them, never both together).
            found = c
                .named_faces()
                .flat_map(|c| c.names())
                .find(|n| n.eq_ignore_ascii_case(name))
                .map(String::from);
        }
    });
    found
}

/// Whether `name` is the name of a nonlegendary creature card in the Oracle
/// card reference (rules 108.1, 201.2a), a double-faced card's back face
/// included, judged by that face; a token's name alone isn't one. The
/// compiled cards' names are collected once, when all of them are there.
pub fn is_nonlegendary_creature_name(name: &str) -> bool {
    fn names(card: &CardDefinition) -> impl Iterator<Item = &str> {
        card.named_faces()
            .filter(|c| !c.is_token && c.is_creature() && !c.is_legendary())
            .flat_map(|c| c.names())
    }
    static COMPILED: std::sync::OnceLock<std::collections::HashSet<String>> =
        std::sync::OnceLock::new();
    let collect = || {
        compiled()
            .map(|c| (c.all)())
            .unwrap_or_default()
            .into_iter()
            .flat_map(names)
            .map(String::from)
            .collect()
    };
    let some;
    let compiled = match compiled().is_none_or(|c| (c.complete)()) {
        true => COMPILED.get_or_init(collect),
        false => {
            some = collect();
            &some
        }
    };
    compiled.contains(name) || registered().values().any(|c| names(c).any(|n| n == name))
}

/// Every implemented card (compiled and registered) as `(oracle id, name)`,
/// sorted by oracle id. Builds every compiled card.
pub fn implemented() -> Vec<(OracleId, String)> {
    let mut all = BTreeMap::new();
    for_each_card(|c| {
        if let Some(id) = &c.oracle_id {
            all.entry(id.clone()).or_insert_with(|| c.name.clone());
        }
    });
    all.into_iter().collect()
}

/// A compiled token's definition, by its token oracle id: what rules code
/// that makes a token (a keyword action such as investigate) creates.
pub fn token(id: &OracleId) -> Option<CardDefinition> {
    compiled().and_then(|c| (c.token)(id))
}

/// The printing of a card in `set`, if that set prints it (display only;
/// the printings table comes with the compiled cards).
pub fn printing_in(id: &OracleId, set: &str) -> Option<Printing> {
    compiled().and_then(|c| (c.printing_in)(id, set))
}

/// A compiled card's or token's Oracle text, from the card data (display
/// only: nothing in the rules reads it); none for a registered card.
pub fn oracle_text(id: &OracleId) -> Option<&'static str> {
    compiled().and_then(|c| (c.oracle_text)(id))
}

/// Every card's and token's Oracle text in the display data (the JSON
/// `display_data` in `crates/cards/data/build.rs` writes: `{ "cards": { oracle
/// id: { "text", .. } }, "tokens": { .. } }`), by oracle id: what a card
/// source's [`CompiledCards::oracle_text`] reads, parsed once by each.
pub fn oracle_texts_in_display_data(display: &str) -> std::collections::HashMap<String, String> {
    let display: serde_json::Value =
        serde_json::from_str(display).unwrap_or(serde_json::Value::Null);
    let mut texts = std::collections::HashMap::new();
    for group in ["cards", "tokens"] {
        let Some(map) = display[group].as_object() else {
            continue;
        };
        for (id, card) in map {
            if let Some(text) = card["text"].as_str() {
                texts.insert(id.clone(), text.to_string());
            }
        }
    }
    texts
}

/// The card a deck list or a position names: an oracle id, followed for a
/// card with circled colors (rule 207.5) by `+` and the letters of the
/// two its owner circled ("<oracle id>+WU"). `None` for an unknown card,
/// or colors that can't be circled so.
pub fn listed_card(listed: &OracleId) -> Option<CardDefinition> {
    let Some((id, letters)) = listed.as_str().split_once('+') else {
        return card(listed);
    };
    let colors: Vec<Color> = letters
        .chars()
        .map(|l| Color::ALL.into_iter().find(|c| c.symbol() == l))
        .collect::<Option<_>>()?;
    let card = card(&OracleId::new(id))?;
    let circles = card.abilities.iter().any(|a| match a {
        Ability::Activated(a) => a.effect.mana_produced() == Some(&ManaProduce::CircledColors),
        _ => false,
    });
    (circles && colors.len() == 2 && colors[0] != colors[1])
        .then(|| card.with_circled_colors(&colors))
}

/// Builds a deck from oracle ids (`listed_card`); `Err` is the first unknown id, or the
/// first that can't be in a deck (rule 713.1b: a meld pair's combined back
/// face).
pub fn deck(ids: &[OracleId]) -> Result<Vec<CardDefinition>, OracleId> {
    ids.iter()
        .map(|id| {
            listed_card(id)
                .filter(|c| !c.is_meld_back_face())
                .ok_or_else(|| id.clone())
        })
        .collect()
}

/// Builds a deck from card names; `Err` is the first unknown name.
pub fn deck_named(names: &[&str]) -> Result<Vec<CardDefinition>, String> {
    names
        .iter()
        .map(|n| {
            card_named(n)
                .filter(|c| !c.is_meld_back_face())
                .ok_or_else(|| n.to_string())
        })
        .collect()
}
