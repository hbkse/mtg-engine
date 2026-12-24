use crate::ids::MEKLETH_BERSERKER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mek'leth Berserker: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEKLETH_BERSERKER,
        "Mek'leth Berserker",
        "{3}{R}",
        &["Klingon", "Berserker"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Menace])
}
