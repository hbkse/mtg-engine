use crate::ids::FELHIDE_MINOTAUR;
use mtg_engine_core::card::CardDefinition;

// Felhide Minotaur: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELHIDE_MINOTAUR,
        "Felhide Minotaur",
        "{2}{B}",
        &["Minotaur"],
        2,
        3,
    )
}
