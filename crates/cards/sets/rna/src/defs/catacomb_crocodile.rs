use crate::ids::CATACOMB_CROCODILE;
use mtg_engine_core::card::CardDefinition;

// Catacomb Crocodile: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATACOMB_CROCODILE,
        "Catacomb Crocodile",
        "{4}{B}",
        &["Crocodile"],
        3,
        7,
    )
}
