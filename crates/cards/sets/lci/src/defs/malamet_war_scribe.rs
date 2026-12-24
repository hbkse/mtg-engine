use crate::helpers::*;
use crate::ids::MALAMET_WAR_SCRIBE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Malamet War Scribe: When this creature enters, creatures you control get +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALAMET_WAR_SCRIBE,
        "Malamet War Scribe",
        "{3}{W}{W}",
        &["Cat", "Warrior"],
        4,
        3,
    )
    .with_ability(
        Ability::when_enters(pump_team(2, 1)).with_text(
            "When this creature enters, creatures you control get +2/+1 until end of turn.",
        ),
    )
}
