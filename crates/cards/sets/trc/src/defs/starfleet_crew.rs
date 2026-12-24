use crate::ids::STARFLEET_CREW;
use mtg_engine_core::card::CardDefinition;

// Starfleet Crew: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARFLEET_CREW,
        "Starfleet Crew",
        "{1}{W}",
        &["Officer"],
        2,
        3,
    )
}
