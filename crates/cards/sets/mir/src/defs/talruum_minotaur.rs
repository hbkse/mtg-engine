use crate::ids::TALRUUM_MINOTAUR;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;

// Talruum Minotaur: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALRUUM_MINOTAUR,
        "Talruum Minotaur",
        "{2}{R}{R}",
        &["Minotaur", "Berserker"],
        3,
        3,
    )
    .with_keywords(&[Haste])
}
