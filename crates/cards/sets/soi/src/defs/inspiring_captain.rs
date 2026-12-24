use crate::helpers::*;
use crate::ids::INSPIRING_CAPTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Inspiring Captain: When this creature enters, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRING_CAPTAIN,
        "Inspiring Captain",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(pump_team(1, 1)).with_text(
            "When this creature enters, creatures you control get +1/+1 until end of turn.",
        ),
    )
}
