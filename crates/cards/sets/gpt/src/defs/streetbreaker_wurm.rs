use crate::ids::STREETBREAKER_WURM;
use mtg_engine_core::card::CardDefinition;

// Streetbreaker Wurm:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STREETBREAKER_WURM,
        "Streetbreaker Wurm",
        "{3}{R}{G}",
        &["Wurm"],
        6,
        4,
    )
}
