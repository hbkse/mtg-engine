use crate::ids::HOSTILE_MINOTAUR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hostile Minotaur: Haste (This creature can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOSTILE_MINOTAUR,
        "Hostile Minotaur",
        "{3}{R}",
        &["Minotaur"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
}
