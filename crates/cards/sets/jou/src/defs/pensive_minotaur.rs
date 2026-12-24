use crate::ids::PENSIVE_MINOTAUR;
use mtg_engine_core::card::CardDefinition;

// Pensive Minotaur:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PENSIVE_MINOTAUR,
        "Pensive Minotaur",
        "{2}{R}",
        &["Minotaur", "Warrior"],
        2,
        3,
    )
}
