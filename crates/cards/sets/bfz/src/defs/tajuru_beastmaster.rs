use crate::helpers::*;
use crate::ids::TAJURU_BEASTMASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Tajuru Beastmaster: Rally — Whenever this creature or another Ally you control enters, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAJURU_BEASTMASTER,
        "Tajuru Beastmaster",
        "{5}{G}",
        &["Elf", "Warrior", "Ally"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            pump_team(1, 1),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, creatures you control get +1/+1 until end of turn."),
    )
}
