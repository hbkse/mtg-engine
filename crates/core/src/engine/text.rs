//! Text-changing effects (rule 612), applied in layer 3 (613.1c).
//!
//! Rules implemented here:
//! - 612.1: an effect changes an object's text: here, the words of its
//!   rules text (its abilities) and of its type line.
//! - 612.2: only words used as what they are change: a color word used as
//!   a color (the colors an ability's filters, effects and tokens mention)
//!   or a basic land type used as a land type (subtypes, and the type a
//!   landwalk ability names, 702.14a). Never the name,
//!   even if it contains the word, and never the mana cost or the object's
//!   own colors, which aren't text.
//! - 612.3: abilities an object gains from other effects aren't its text,
//!   so they're unaffected: the change is applied to the printed (or
//!   copied) text before any ability is added (layer 6 comes later).
//! - 612.5 / 701.12h: exchanging text boxes replaces all of each object's
//!   rules text with the other's, as it was then.
//! - 612.4: a token's text is the text the effect that created it gave
//!   it, and it can be changed the same way.
//! - 612.2a: a creature type that defines both a token's types and its name
//!   in a token-making ability is used as a creature type, so both change.

use crate::ability::{Ability, Keyword, StaticAbility};
use crate::card::CardDefinition;
use crate::effect::TextWord;
use crate::ids::ObjectId;
use crate::mana::Color;
use crate::shared::Shared;
use crate::state::{ContinuousEffectKind, GameState};
use crate::zone::Zone;
use serde_json::Value;
use std::sync::Arc;

/// What a text-changing effect does.
enum Change {
    /// The first word becomes the second (612.1).
    Word(TextWord, TextWord),
    /// The rules text becomes this (612.5).
    RulesText(Shared<Vec<Ability>>, Vec<Color>),
}

/// Applies the text-changing effects on `id` to `card`, in timestamp order
/// (613.7).
pub(crate) fn apply(s: &GameState, id: ObjectId, card: &mut Arc<CardDefinition>) {
    let mut changes: Vec<(u64, Change)> = s
        .continuous_effects
        .iter()
        .filter(|e| e.affected.contains(&id))
        .filter_map(|e| match &e.kind {
            ContinuousEffectKind::ChangeText { from, to } => {
                Some((e.timestamp, Change::Word(from.clone(), to.clone())))
            }
            ContinuousEffectKind::RulesText {
                abilities,
                circled_colors,
            } => Some((
                e.timestamp,
                Change::RulesText(abilities.clone(), circled_colors.clone()),
            )),
            _ => None,
        })
        .collect();
    if s.object(id)
        .is_some_and(|o| o.is_on_battlefield() || o.zone == Zone::Stack)
    {
        changes.extend(color_word_changes(s));
    }
    if changes.is_empty() {
        return;
    }
    change_text(changes, card);
}

/// Rule 601.2a: a card being cast is on the stack before its targets are
/// chosen, so its text is already as `ColorWordsBecomeChosen` changes it.
pub(crate) fn as_cast(s: &GameState, card: &Arc<CardDefinition>) -> Arc<CardDefinition> {
    let mut card = card.clone();
    let changes = color_word_changes(s);
    if !changes.is_empty() {
        change_text(changes, &mut card);
    }
    card
}

/// Makes the changes to `card`, in timestamp order (613.7).
fn change_text(mut changes: Vec<(u64, Change)>, card: &mut Arc<CardDefinition>) {
    changes.sort_by_key(|(ts, _)| *ts);
    let card = Arc::make_mut(card);
    for (_, change) in changes {
        let (from, to) = match &change {
            Change::Word(from, to) => (from, to),
            Change::RulesText(text, circled) => {
                card.abilities = text.clone();
                card.circled_colors = circled.clone();
                // Rules 208.2 / 604.3: a "*" the text no longer defines
                // is 0; one it does is set by layer 7a.
                if card.is_creature() {
                    card.power = card.power.or(Some(0));
                    card.toughness = card.toughness.or(Some(0));
                }
                continue;
            }
        };
        // The type line: basic land types and creature types among the
        // subtypes.
        if let (TextWord::BasicLandType(f), TextWord::BasicLandType(t))
        | (TextWord::CreatureType(f), TextWord::CreatureType(t)) = (from, to)
        {
            for sub in &mut card.subtypes {
                if sub == f {
                    *sub = t.clone();
                }
            }
        }
        let Ok(mut abilities) = serde_json::to_value(&card.abilities) else {
            continue;
        };
        replace_words(&mut abilities, from, to);
        if let Ok(changed) = serde_json::from_value(abilities) {
            card.abilities = changed;
        }
    }
}

/// "All instances of color words in the text of spells and permanents are
/// changed to the chosen color word" (`StaticAbility::ColorWordsBecomeChosen`).
/// Rule 613.6 / 613.8: an effect of this layer isn't stopped by a
/// later layer, so the ability is read from the source's copiable values.
fn color_word_changes(s: &GameState) -> Vec<(u64, Change)> {
    let word = Ability::Static(StaticAbility::ColorWordsBecomeChosen);
    s.permanents()
        .filter(|p| !p.face_down && p.card.abilities.contains(&word))
        .filter_map(|p| Some((p.timestamp, p.chosen_color?)))
        .flat_map(|(timestamp, chosen)| {
            Color::ALL
                .into_iter()
                .filter(move |c| *c != chosen)
                .map(move |c| {
                    let to = TextWord::Color(chosen);
                    (timestamp, Change::Word(TextWord::Color(c), to))
                })
        })
        .collect()
}

/// Keys whose values are colors used as colors (`Color` is the object
/// filter predicate; `ManaSymbols` and `ManaSymbolOf` are "red mana
/// symbols", `as_color` "as though it were red mana").
const COLOR_KEYS: [&str; 8] = [
    "colors",
    "Color",
    "set_colors",
    "add_colors",
    "Devotion",
    "ManaSymbols",
    "ManaSymbolOf",
    "as_color",
];
/// Keys whose values are subtypes used as types (`Subtype` is the object
/// filter predicate).
const SUBTYPE_KEYS: [&str; 4] = ["subtypes", "Subtype", "add_subtypes", "set_subtypes"];

/// The name a token definition's subtypes give it (rule 111.4), if any.
fn subtypes_token_name(token: &serde_json::Map<String, Value>) -> Option<String> {
    let subtypes = token.get("subtypes")?.as_array()?;
    let subtypes: Vec<&str> = subtypes.iter().filter_map(Value::as_str).collect();
    (!subtypes.is_empty()).then(|| crate::card::token_name(&subtypes.join(" "), &subtypes))
}

fn replace_words(v: &mut Value, from: &TextWord, to: &TextWord) {
    match v {
        Value::Object(map) => {
            // Rules 612.2a / 111.4: a token named by its subtypes ("Goblin
            // Soldier Token") is renamed with them.
            let named_by_subtypes = map.get("is_token") == Some(&Value::Bool(true))
                && map.get("name").and_then(Value::as_str) == subtypes_token_name(map).as_deref();
            // "Spend white mana as though it were red mana": both are color
            // words (elsewhere `mana` is a symbol, 107.4).
            let spends_as = map.contains_key("as_color") || map.contains_key("abilities_of");
            for (key, value) in map.iter_mut() {
                let words = match (from, to) {
                    (TextWord::Color(f), TextWord::Color(t))
                        if COLOR_KEYS.contains(&key.as_str()) || (spends_as && key == "mana") =>
                    {
                        serde_json::to_value(f)
                            .ok()
                            .zip(serde_json::to_value(t).ok())
                    }
                    (TextWord::BasicLandType(f), TextWord::BasicLandType(t))
                    | (TextWord::CreatureType(f), TextWord::CreatureType(t))
                        if SUBTYPE_KEYS.contains(&key.as_str()) =>
                    {
                        Some((Value::String(f.clone()), Value::String(t.clone())))
                    }
                    _ => None,
                };
                match (words, value) {
                    (Some((f, t)), Value::Array(items)) => {
                        for item in items.iter_mut() {
                            if *item == f {
                                *item = t.clone();
                            }
                        }
                    }
                    // A single color ("devotion to black" is a list).
                    (Some((f, t)), value) if *value == f => *value = t,
                    (_, value) => replace_words(value, from, to),
                }
            }
            if named_by_subtypes && let Some(name) = subtypes_token_name(map) {
                map.insert("name".into(), Value::String(name));
            }
        }
        Value::Array(items) => {
            for item in items {
                replace_words(item, from, to);
            }
        }
        // Rule 702.14a: "swampwalk" names a land type, wherever the text
        // names the ability.
        Value::String(word) => {
            if let (TextWord::BasicLandType(f), TextWord::BasicLandType(t)) = (from, to)
                && let (Some(f), Some(t)) = (Keyword::landwalk(f), Keyword::landwalk(t))
                && serde_json::from_value::<Keyword>(Value::String(word.clone())).ok() == Some(f)
                && let Ok(changed) = serde_json::to_value(t)
            {
                *v = changed;
            }
        }
        _ => {}
    }
}
