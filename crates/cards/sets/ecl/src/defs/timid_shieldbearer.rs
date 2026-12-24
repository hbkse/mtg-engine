use crate::helpers::*;
use crate::ids::TIMID_SHIELDBEARER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Timid Shieldbearer: {4}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIMID_SHIELDBEARER,
        "Timid Shieldbearer",
        "{1}{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{4}{W}")], vec![], pump_team(1, 1))
            .with_text("{4}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
