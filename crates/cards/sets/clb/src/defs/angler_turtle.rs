use crate::helpers::*;
use crate::ids::ANGLER_TURTLE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Angler Turtle: Hexproof
// Creatures your opponents control attack each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGLER_TURTLE,
        "Angler Turtle",
        "{5}{U}{U}",
        &["Turtle"],
        5,
        7,
    )
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: opponents_creatures(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
