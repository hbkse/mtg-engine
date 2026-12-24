use crate::helpers::*;
use crate::ids::KLINGON_STRIKE_FORCE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Klingon Strike Force: Trample (This creature can deal excess combat damage to the player it's attacking.)
// Haste (This creature can attack and {T} as soon as it comes under your control.)
// When this creature dies, it deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KLINGON_STRIKE_FORCE,
        "Klingon Strike Force",
        "{3}{R}{R}",
        &["Klingon", "Warrior"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::when_dies(damage_each_opponent(2))
            .with_text("When this creature dies, it deals 2 damage to each opponent."),
    )
}
