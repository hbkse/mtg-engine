use crate::helpers::*;
use crate::ids::STING_SLINGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Sting-Slinger: {1}{R}, {T}, Blight 1: This creature deals 2 damage to each opponent. (To blight 1, put a -1/-1 counter on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STING_SLINGER,
        "Sting-Slinger",
        "{2}{R}",
        &["Goblin", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{1}{R}")), Cost::Tap, Cost::blight(1)],
            vec![],
            each_opponent_damage(2),
        )
        .with_text("{1}{R}, {T}, Blight 1: This creature deals 2 damage to each opponent."),
    )
}
