use crate::ids::KAMI_OF_OLD_STONE;
use mtg_engine_core::card::CardDefinition;

// Kami of Old Stone: (no abilities)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_OLD_STONE,
        "Kami of Old Stone",
        "{3}{W}",
        &["Spirit"],
        1,
        7,
    )
}
