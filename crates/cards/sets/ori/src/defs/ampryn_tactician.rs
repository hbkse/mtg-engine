use crate::helpers::*;
use crate::ids::AMPRYN_TACTICIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Ampryn Tactician: When this creature enters, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMPRYN_TACTICIAN,
        "Ampryn Tactician",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(pump_team(1, 1)).with_text(
            "When this creature enters, creatures you control get +1/+1 until end of turn.",
        ),
    )
}
