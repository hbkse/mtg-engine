use crate::helpers::*;
use crate::ids::WITTY_ROASTMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Witty Roastmaster: Alliance — Whenever another creature you control enters, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITTY_ROASTMASTER,
        "Witty Roastmaster",
        "{2}{R}",
        &["Devil", "Citizen"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], each_opponent_damage(1))
            .with_text("Alliance — Whenever another creature you control enters, this creature deals 1 damage to each opponent."),
    )
}
