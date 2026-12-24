use crate::helpers::*;
use crate::ids::INSPIRING_UNICORN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Inspiring Unicorn: Whenever this creature attacks, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRING_UNICORN,
        "Inspiring Unicorn",
        "{2}{W}{W}",
        &["Unicorn"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], pump_team(1, 1)).with_text(
            "Whenever this creature attacks, creatures you control get +1/+1 until end of turn.",
        ),
    )
}
