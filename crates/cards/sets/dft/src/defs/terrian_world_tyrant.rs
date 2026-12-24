use crate::ids::TERRIAN_WORLD_TYRANT;
use mtg_engine_core::card::CardDefinition;

// Terrian, World Tyrant has no rules text.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRIAN_WORLD_TYRANT,
        "Terrian, World Tyrant",
        "{2}{G}{G}{G}",
        &["Dinosaur", "Ooze"],
        9,
        7,
    )
    .legendary()
}
