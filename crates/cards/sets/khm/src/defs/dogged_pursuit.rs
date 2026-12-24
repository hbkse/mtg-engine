use crate::helpers::*;
use crate::ids::DOGGED_PURSUIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Dogged Pursuit: At the beginning of your end step, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DOGGED_PURSUIT, "Dogged Pursuit", "{3}{B}").with_ability(
        Ability::triggered(Trigger::your_end_step(), vec![], drain(1)).with_text(
            "At the beginning of your end step, each opponent loses 1 life and you gain 1 life.",
        ),
    )
}
