use crate::ids::TRAINED_ARMODON;
use mtg_engine_core::card::CardDefinition;

// Trained Armodon: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAINED_ARMODON,
        "Trained Armodon",
        "{1}{G}{G}",
        &["Elephant"],
        3,
        3,
    )
}
