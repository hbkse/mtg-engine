use crate::ids::IRONCLAD_KROVOD;
use mtg_engine_core::card::CardDefinition;

// Ironclad Krovod: (no abilities)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONCLAD_KROVOD,
        "Ironclad Krovod",
        "{3}{W}",
        &["Beast"],
        2,
        5,
    )
}
