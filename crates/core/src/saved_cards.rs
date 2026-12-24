//! How a serialized state writes its cards, so that a saved state plays each
//! card as the engine defines it when the state is loaded, not as it was
//! defined when the state was saved: a card bug fixed since is fixed in old
//! saves (prepared positions, states saved by a client) too.
//!
//! A game object's card (`GameObject::card` and `original_card`, and the
//! two cards of a melded permanent, `GameObject::melded`; the
//! snapshots in `GameState::last_known` are game objects too), a
//! `LastKnown`'s card and a sideboard card are each written as one of:
//!
//! - a [`CardRef`], `{ "oracle_id", "back"?, "flipped"?, "printing"? }`,
//!   when the definition is exactly the registry's card with that face up
//!   (rule 712.6), or that half of a flip card (710.1), and that printing shown: the printed card. Loading resolves it
//!   from the registry; a reference to a card the registry doesn't have
//!   (blocked or removed since the state was saved) fails to load, naming
//!   the card.
//! - the whole `CardDefinition` otherwise: a token's (rule 111.4: the
//!   effect that made it defines it), a definition without an oracle id
//!   (an unknown card, a test card), a card the registry doesn't have (it
//!   loads as written: the registry has nothing better), and a definition
//!   the game changed: copiable values with exceptions (707.9b), a choice
//!   made as it entered (614.12), last known characteristics with effects
//!   applied (613), an Adventure's or a prepare spell's characteristics
//!   (716.3b, 723.3c). A changed definition of a registered card is marked
//!   `"inline": true`, and loads as written.
//!
//! An inline definition without the mark (every state saved before cards
//! were saved by reference, and the form [`with_definitions_inline`]
//! writes for clients) is taken for the printed card when it can be one: a
//! non-token with the oracle id of a registered card, with that card's name
//! on the face that's up, that hasn't had an "as this enters, it becomes"
//! choice applied (its registered face has `StaticAbility::AsEntersBecomes`
//! and it doesn't). It loads as the registry's card, keeping its face and
//! printing, and prototyped if it was (719.3b). Anything else loads as written. (An old save's last known
//! characteristics of a printed card, judged by this rule, load as the
//! printed card: they matter only until the end of the turn they were
//! recorded in.) One that no longer reads as a definition at all (written
//! with card vocabulary renamed or reshaped since) loads as the registry's
//! card with the face of that name up, when it names one; otherwise it
//! fails to load.
//!
//! A token, and the spell in a card's inset frame (a prepare spell, an
//! Adventure, an Omen), are always written whole, and load as the engine
//! defines them now unless the game changed them ([`part_or_token`]).
//!
//! A JSON round trip gives the same state: a reference is written only when
//! resolving it gives the definition back exactly.
//!
//! The game's card table (`GameState::card_table`) follows the same rule,
//! by reference in both forms (see [`table`]), a registered token too
//! (`{ "oracle_id", "token": true }`); loading completes it from the
//! state's cards (`GameState::complete_card_table`), which is how a state
//! saved before games carried their tables gets one.

use crate::ability::{Ability, StaticAbility};
use crate::card::{CardDefinition, OracleId, Printing};
use crate::mana::Color;
use crate::registry;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::cell::Cell;
use std::sync::Arc;

/// A printed card in a saved state: the registry's card with this oracle
/// id, with this face up and this printing shown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CardRef {
    /// The card's oracle id; the registry has its definition.
    pub oracle_id: OracleId,
    /// Rule 712.6: the back face of a double-faced card is up.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub back: bool,
    /// Rule 710.1b: the bottom half of a flip card.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flipped: bool,
    /// The printing shown (`CardDefinition::printing`, display only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printing: Option<Printing>,
    /// Rule 207.5: the colors circled on this copy of the card
    /// (`CardDefinition::circled_colors`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub circled: Vec<Color>,
    /// It's the engine's token with that oracle id (only in the game's
    /// card table, `GameState::card_table`), not a card.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub token: bool,
}

impl CardRef {
    /// The definition this stands for: the registry's card with that face
    /// up and that printing (or its token, for a token's reference). `Err` if the registry doesn't have the card,
    /// or it has no back face to put up.
    pub fn resolve(&self) -> Result<CardDefinition, String> {
        if self.token {
            return registry::token(&self.oracle_id).ok_or_else(|| {
                format!(
                    "the saved token {} isn't a token the engine has",
                    self.oracle_id
                )
            });
        }
        let card = registry::card(&self.oracle_id).ok_or_else(|| {
            format!(
                "the saved card {} isn't a card the engine has (blocked or removed since the state was saved)",
                self.oracle_id
            )
        })?;
        let name = card.name.clone();
        printed_form(card, (self.back, self.flipped), self.printing.clone())
            .map(|c| c.with_circled_colors(&self.circled))
            .ok_or_else(|| format!("the saved card {name} has no such face"))
    }

    /// The reference that stands for `card`, if it's a printed card: one
    /// whose resolution gives `card` back exactly.
    pub fn of(card: &CardDefinition) -> Option<CardRef> {
        if card.is_token || card.unknown {
            return None;
        }
        let reference = CardRef {
            oracle_id: card.oracle_id.clone()?,
            back: card.is_back_face(),
            flipped: card.is_bottom_half(),
            printing: card.printing.clone(),
            circled: card.circled_colors.clone(),
            token: false,
        };
        let registered = registry::card(&reference.oracle_id)?;
        let form = printed_form(
            registered,
            (reference.back, reference.flipped),
            reference.printing.clone(),
        )?
        .with_circled_colors(&reference.circled);
        (form == *card).then_some(reference)
    }
}

/// The registry's `card` with the back face up if `back`, or the bottom
/// half of a flip card if `flipped`, showing `printing`; `None` if it has
/// no such face or half.
fn printed_form(
    mut card: CardDefinition,
    (back, flipped): (bool, bool),
    printing: Option<Printing>,
) -> Option<CardDefinition> {
    card.printing = printing;
    match (back, flipped) {
        (true, _) => card.turned_over(),
        (_, true) => card.other_half_up(),
        _ => Some(card),
    }
}

/// The printed card an unmarked inline definition is taken for (see the
/// module documentation), if any.
fn printed(card: &CardDefinition) -> Option<CardDefinition> {
    if card.is_token || card.unknown {
        return None;
    }
    let registered = registry::card(card.oracle_id.as_ref()?)?;
    let form = printed_form(
        registered,
        (card.is_back_face(), card.is_bottom_half()),
        card.printing.clone(),
    )?
    .with_circled_colors(&card.circled_colors);
    // Rules 719.3b-d: a prototyped spell or permanent is the printed card
    // prototyped.
    let form = if card.is_prototyped {
        form.prototyped()?
    } else {
        form
    };
    // Rule 614.12: "as this enters, it becomes ..." was applied to it.
    let becomes = |c: &CardDefinition| {
        c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Static(StaticAbility::AsEntersBecomes { .. })))
    };
    // Rule 708.11: "as this enters or is turned face up, it becomes ..."
    // stays on the card; a choice applied shows in its values.
    let face_up_becomes = |c: &CardDefinition| {
        c.abilities.iter().any(|a| {
            matches!(a, Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(inner))
                if matches!(**inner, StaticAbility::AsEntersBecomes { .. }))
        })
    };
    let face_up_applied = face_up_becomes(card)
        && (
            card.power,
            card.toughness,
            &card.types,
            &card.subtypes,
            card.abilities.len(),
        ) != (
            form.power,
            form.toughness,
            &form.types,
            &form.subtypes,
            form.abilities.len(),
        );
    (form.name == card.name && !face_up_applied && (becomes(card) || !becomes(&form)))
        .then_some(form)
}

/// Whether `card` has the oracle id of a registered card (not a token's).
fn registered(card: &CardDefinition) -> bool {
    !card.is_token
        && !card.unknown
        && card
            .oracle_id
            .as_ref()
            .is_some_and(|id| registry::card(id).is_some())
}

thread_local! {
    /// Set while [`with_definitions_inline`] runs.
    static INLINE: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` (which serializes states) with every card written as its whole
/// definition, printed cards unmarked: the form a client that reads cards'
/// characteristics from the state gets (the wasm build returns states this
/// way). It loads back as the same state, by the rule for unmarked inline
/// definitions.
pub fn with_definitions_inline<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            INLINE.with(|i| i.set(self.0));
        }
    }
    let _restore = Restore(INLINE.with(|i| i.replace(true)));
    f()
}

/// A whole definition marked as changed by the game.
#[derive(Serialize)]
struct Marked<'a> {
    inline: bool,
    #[serde(flatten)]
    card: &'a CardDefinition,
}

fn write<S: Serializer>(card: &CardDefinition, s: S) -> Result<S::Ok, S::Error> {
    match CardRef::of(card) {
        Some(reference) if !INLINE.with(Cell::get) => reference.serialize(s),
        Some(_) => card.serialize(s),
        None if registered(card) => Marked { inline: true, card }.serialize(s),
        None => card.serialize(s),
    }
}

fn read<'de, D: Deserializer<'de>>(d: D) -> Result<CardDefinition, D::Error> {
    read_value(serde_json::Value::deserialize(d)?).map_err(D::Error::custom)
}

/// A saved card (see the module documentation) from its JSON.
fn read_value(mut value: serde_json::Value) -> Result<CardDefinition, String> {
    let Some(fields) = value.as_object_mut() else {
        return Err("a saved card is a JSON object".into());
    };
    if !fields.contains_key("name") {
        let reference: CardRef = serde_json::from_value(value).map_err(|e| e.to_string())?;
        return reference.resolve();
    }
    let marked = fields
        .remove("inline")
        .is_some_and(|m| m.as_bool() == Some(true));
    name_tokens(&mut value);
    let saved = (!marked).then(|| value.clone());
    let card: CardDefinition = match serde_json::from_value(value) {
        Ok(card) => part_or_token(&card).unwrap_or(card),
        Err(e) => {
            return saved
                .as_ref()
                .and_then(printed_by_name)
                .ok_or_else(|| e.to_string());
        }
    };
    Ok(match marked {
        true => card,
        false => printed(&card).unwrap_or(card),
    })
}

/// Gives every token in a saved card, itself or one its abilities make, that
/// was saved under its subtypes alone ("Soldier", as the engine once named
/// it) its name by rule 111.4 ("Soldier Token"). A token copying a card keeps
/// the card's name ("Juggernaut").
fn name_tokens(saved: &mut serde_json::Value) {
    use serde_json::Value;
    match saved {
        Value::Array(items) => items.iter_mut().for_each(name_tokens),
        Value::Object(fields) => {
            let copies_a_card = || {
                let id = fields.get("oracle_id").and_then(Value::as_str);
                id.is_some_and(|id| registry::card(&OracleId::new(id)).is_some())
            };
            if fields.get("is_token") == Some(&Value::Bool(true))
                && let Some(Value::String(name)) = fields.get("name")
                && let Some(Value::Array(subtypes)) = fields.get("subtypes")
                && !copies_a_card()
            {
                let subtypes: Vec<&str> = subtypes.iter().filter_map(Value::as_str).collect();
                let name = crate::card::token_name(name, &subtypes);
                fields.insert("name".into(), Value::String(name));
            }
            fields.values_mut().for_each(name_tokens);
        }
        _ => {}
    }
}

/// The registry's definition of a prepare spell, an Adventure or an Omen (a
/// card's inset frame, rules 716.2, 721.2, 723.2) or of a token, saved whole:
/// those are never written by reference, but the engine has them too. It must
/// have the saved one's every characteristic, and as many abilities, of the
/// same kinds; otherwise the game changed it, and it's kept as saved.
fn part_or_token(saved: &CardDefinition) -> Option<CardDefinition> {
    let id = saved.oracle_id.as_ref()?;
    let mut current = if saved.is_token {
        registry::token(id)?
    } else if saved.is_prepare_spell {
        *registry::card(id)?.prepare_spell?
    } else if saved.is_inset_spell {
        *registry::card(id)?.inset_spell?
    } else {
        return None;
    };
    current.printing = saved.printing.clone();
    let without_abilities = |card: &CardDefinition| CardDefinition {
        abilities: Default::default(),
        ..card.clone()
    };
    let kinds = |card: &CardDefinition| -> Vec<_> {
        card.abilities.iter().map(std::mem::discriminant).collect()
    };
    (without_abilities(saved) == without_abilities(&current) && kinds(saved) == kinds(&current))
        .then_some(current)
}

/// The printed card an unmarked inline definition that no longer reads as
/// a `CardDefinition` (saved with vocabulary since renamed or reshaped) is
/// taken for: a non-token with the oracle id of a registered card and the
/// name of one of its faces, with that face up and its saved printing. It
/// would load as that card anyway (see the module documentation), so its
/// outdated abilities don't matter.
fn printed_by_name(saved: &serde_json::Value) -> Option<CardDefinition> {
    if saved["is_token"].as_bool() == Some(true) || saved["unknown"].as_bool() == Some(true) {
        return None;
    }
    let oracle_id: OracleId = serde_json::from_value(saved["oracle_id"].clone()).ok()?;
    let name = saved["name"].as_str()?;
    let printing: Option<Printing> = serde_json::from_value(saved["printing"].clone()).ok()?;
    let registered = registry::card(&oracle_id)?;
    [(false, false), (true, false), (false, true)]
        .into_iter()
        .find_map(|face| {
            printed_form(registered.clone(), face, printing.clone()).filter(|c| c.name == name)
        })
}

/// A saved card's JSON schema: a printed card by reference, or a whole
/// definition (see the module documentation).
#[derive(schemars::JsonSchema)]
#[serde(untagged)]
#[allow(dead_code, clippy::large_enum_variant)]
pub enum SavedCard {
    /// A printed card: the registry's definition.
    Printed(CardRef),
    /// A whole definition.
    Inline(InlineCard),
}

/// A whole definition in a saved state.
#[derive(schemars::JsonSchema)]
#[allow(dead_code)]
pub struct InlineCard {
    /// A registered card's definition that the game changed: it loads as
    /// written. Without it, a non-token definition of a registered card
    /// loads as the printed card when it can be one.
    #[serde(default)]
    inline: bool,
    #[serde(flatten)]
    card: CardDefinition,
}

/// `#[serde(with)]` for the game's card table (`GameState::card_table`):
/// an object of oracle id to saved card. Each definition that is a printed
/// card or a registered token is written by reference (`{ "oracle_id" }`)
/// in either form: clients read the cards from the objects, and the table
/// is the engine's. Anything else is written whole. Loading leaves out an
/// entry that no longer loads (a reference to a card the engine doesn't
/// have): the table is completed as the state loads, and a definition the
/// rules then need and can't find refuses the action that needs it.
pub(crate) mod table {
    use super::*;
    use crate::card_table::CardTable;
    use std::collections::BTreeMap;

    #[derive(Serialize)]
    #[serde(transparent)]
    struct Entry<'a>(#[serde(serialize_with = "entry")] &'a CardDefinition);

    fn entry<S: Serializer>(card: &&CardDefinition, s: S) -> Result<S::Ok, S::Error> {
        match token_ref(card).or_else(|| CardRef::of(card)) {
            Some(reference) => reference.serialize(s),
            None => write(card, s),
        }
    }

    pub fn serialize<S: Serializer>(table: &CardTable, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(table.iter().map(|(id, card)| (id, Entry(card))))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<CardTable, D::Error> {
        let saved = BTreeMap::<String, serde_json::Value>::deserialize(d)?;
        let mut table = CardTable::default();
        for value in saved.into_values() {
            if let Ok(card) = read_value(value) {
                table.insert(card);
            }
        }
        Ok(table)
    }
}

/// A token definition as the registry has it, by reference: `{ "oracle_id",
/// "token": true }` (the card table's form for a registered token).
fn token_ref(card: &CardDefinition) -> Option<CardRef> {
    if !card.is_token || card.printing.is_some() {
        return None;
    }
    let id = card.oracle_id.clone()?;
    (registry::token(&id).as_ref() == Some(card)).then_some(CardRef {
        oracle_id: id,
        back: false,
        flipped: false,
        printing: None,
        circled: vec![],
        token: true,
    })
}

/// `#[serde(with)]` for an `Arc<CardDefinition>`.
pub(crate) mod card {
    use super::*;

    pub fn serialize<S: Serializer>(card: &Arc<CardDefinition>, s: S) -> Result<S::Ok, S::Error> {
        write(card, s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Arc<CardDefinition>, D::Error> {
        read(d).map(Arc::new)
    }
}

/// `#[serde(with)]` for an `Option<Arc<CardDefinition>>`.
pub(crate) mod optional_card {
    use super::*;

    #[derive(Serialize, Deserialize)]
    #[serde(transparent)]
    struct One(#[serde(with = "card")] Arc<CardDefinition>);

    pub fn serialize<S: Serializer>(
        card: &Option<Arc<CardDefinition>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        card.as_ref().map(|c| One(c.clone())).serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Arc<CardDefinition>>, D::Error> {
        Ok(Option::<One>::deserialize(d)?.map(|c| c.0))
    }
}

/// `#[serde(with)]` for a `Vec<CardDefinition>`.
pub(crate) mod cards {
    use super::*;

    #[derive(Serialize)]
    #[serde(transparent)]
    struct Write<'a>(#[serde(serialize_with = "write_ref")] &'a CardDefinition);

    fn write_ref<S: Serializer>(card: &&CardDefinition, s: S) -> Result<S::Ok, S::Error> {
        write(card, s)
    }

    #[derive(Deserialize)]
    #[serde(transparent)]
    struct Read(#[serde(deserialize_with = "read")] CardDefinition);

    pub fn serialize<S: Serializer>(cards: &[CardDefinition], s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(cards.iter().map(Write))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<CardDefinition>, D::Error> {
        Ok(Vec::<Read>::deserialize(d)?
            .into_iter()
            .map(|c| c.0)
            .collect())
    }
}

/// `#[serde(with)]` for a `Vec<Arc<CardDefinition>>` (the cards of a melded
/// permanent, `GameObject::melded`).
pub(crate) mod arc_cards {
    use super::*;

    #[derive(Serialize, Deserialize)]
    #[serde(transparent)]
    struct One(#[serde(with = "card")] Arc<CardDefinition>);

    pub fn serialize<S: Serializer>(
        cards: &[Arc<CardDefinition>],
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.collect_seq(cards.iter().map(|c| One(c.clone())))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Vec<Arc<CardDefinition>>, D::Error> {
        Ok(Vec::<One>::deserialize(d)?
            .into_iter()
            .map(|c| c.0)
            .collect())
    }
}
