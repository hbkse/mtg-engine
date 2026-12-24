use crate::ids::ENORMOUS_BALOTH;
use mtg_engine_core::card::CardDefinition;

// Enormous Baloth: (vanilla)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENORMOUS_BALOTH,
        "Enormous Baloth",
        "{6}{G}",
        &["Beast"],
        7,
        7,
    )
}
