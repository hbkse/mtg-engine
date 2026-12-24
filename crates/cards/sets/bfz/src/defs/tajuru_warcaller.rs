use crate::helpers::*;
use crate::ids::TAJURU_WARCALLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Tajuru Warcaller: Rally — Whenever this creature or another Ally you control enters, creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAJURU_WARCALLER,
        "Tajuru Warcaller",
        "{3}{G}{G}",
        &["Elf", "Warrior", "Ally"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            pump_team(2, 2),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, creatures you control get +2/+2 until end of turn."),
    )
}
