use crate::ids::SPOTTER_THOPTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Spotter Thopter: Prototype {3}{U} — 2/3 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Flying
// When this creature enters, scry X, where X is its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPOTTER_THOPTER,
        "Spotter Thopter",
        "{8}",
        &["Thopter"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{3}{U}", 2, 3)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // Rule 608.2h: its power as the ability resolves (the
            // prototyped power when it was cast prototyped, 719.3b).
            Effect::scry(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            }),
        )
        .with_text("When this creature enters, scry X, where X is its power."),
    )
}
