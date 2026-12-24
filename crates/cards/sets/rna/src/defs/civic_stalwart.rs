use crate::helpers::*;
use crate::ids::CIVIC_STALWART;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Civic Stalwart: When this creature enters, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CIVIC_STALWART,
        "Civic Stalwart",
        "{3}{W}",
        &["Elephant", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(pump_team(1, 1)).with_text(
            "When this creature enters, creatures you control get +1/+1 until end of turn.",
        ),
    )
}
