use crate::helpers::*;
use crate::ids::WARREN_ELDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Warren Elder: {3}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARREN_ELDER,
        "Warren Elder",
        "{1}{W}",
        &["Rabbit", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{W}")], vec![], pump_team(1, 1))
            .with_text("{3}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
