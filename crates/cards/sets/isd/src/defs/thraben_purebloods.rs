use crate::ids::THRABEN_PUREBLOODS;
use mtg_engine_core::card::CardDefinition;

// Thraben Purebloods:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRABEN_PUREBLOODS,
        "Thraben Purebloods",
        "{4}{W}",
        &["Dog"],
        3,
        5,
    )
}
