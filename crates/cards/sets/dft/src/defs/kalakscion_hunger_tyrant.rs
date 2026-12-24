use crate::ids::KALAKSCION_HUNGER_TYRANT;
use mtg_engine_core::card::CardDefinition;

// Kalakscion, Hunger Tyrant: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KALAKSCION_HUNGER_TYRANT,
        "Kalakscion, Hunger Tyrant",
        "{1}{B}{B}",
        &["Crocodile"],
        7,
        2,
    )
    .legendary()
}
