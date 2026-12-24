use crate::helpers::*;
use crate::ids::KYOSHI_WARRIORS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Kyoshi Warriors: When this creature enters, create a 1/1 white Ally creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYOSHI_WARRIORS,
        "Kyoshi Warriors",
        "{3}{W}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], create_ally(1))
            .with_text("When this creature enters, create a 1/1 white Ally creature token."),
    )
}
