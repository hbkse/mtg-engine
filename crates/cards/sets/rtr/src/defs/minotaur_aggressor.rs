use crate::ids::MINOTAUR_AGGRESSOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Minotaur Aggressor: First strike, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINOTAUR_AGGRESSOR,
        "Minotaur Aggressor",
        "{6}{R}",
        &["Minotaur", "Berserker"],
        6,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
}
