use crate::ids::WARSHIP_FLIGHT_CREW;
use mtg_engine_core::card::CardDefinition;

// Warship Flight Crew: a 2/2 with no rules text.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARSHIP_FLIGHT_CREW,
        "Warship Flight Crew",
        "{1}{R}",
        &["Klingon", "Pilot"],
        2,
        2,
    )
}
