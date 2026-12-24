use crate::helpers::*;
use crate::ids::WANDERING_MUSICIANS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Wandering Musicians: Whenever this creature attacks, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERING_MUSICIANS,
        "Wandering Musicians",
        "{3}{R/W}",
        &["Human", "Bard", "Ally"],
        2,
        5,
    )
    .with_ability(Ability::when_attacks(pump_team(1, 0)).with_text(
        "Whenever this creature attacks, creatures you control get +1/+0 until end of turn.",
    ))
}
