use crate::ids::RAGING_MINOTAUR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Raging Minotaur: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGING_MINOTAUR,
        "Raging Minotaur",
        "{2}{R}{R}",
        &["Minotaur", "Berserker"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
}
