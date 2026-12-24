use crate::ids::NEMA_SILTLURKER;
use mtg_engine_core::card::*;

// Nema Siltlurker:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEMA_SILTLURKER,
        "Nema Siltlurker",
        "{4}{G}",
        &["Lizard"],
        3,
        5,
    )
}
