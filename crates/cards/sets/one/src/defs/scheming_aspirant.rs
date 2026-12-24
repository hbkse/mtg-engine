use crate::helpers::*;
use crate::ids::SCHEMING_ASPIRANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Scheming Aspirant: Whenever you proliferate, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCHEMING_ASPIRANT,
        "Scheming Aspirant",
        "{1}{B}",
        &["Phyrexian", "Advisor"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::proliferates(Who::You), vec![], drain(2))
            .with_text("Whenever you proliferate, each opponent loses 2 life and you gain 2 life."),
    )
}
