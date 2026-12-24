use crate::ids::CURSED_MINOTAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Cursed Minotaur: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURSED_MINOTAUR,
        "Cursed Minotaur",
        "{2}{B}",
        &["Zombie", "Minotaur"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Menace])
}
