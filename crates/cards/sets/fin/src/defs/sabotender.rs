use crate::helpers::*;
use crate::ids::SABOTENDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sabotender: Reach
// Landfall — Whenever a land you control enters, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SABOTENDER, "Sabotender", "{1}{R}", &["Plant"], 2, 1)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(landfall(), vec![], damage_each_opponent(1))
                .with_text("Landfall — Whenever a land you control enters, this creature deals 1 damage to each opponent."),
        )
}
