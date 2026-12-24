use crate::ids::DAUTHI_MARAUDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Dauthi Marauder: Shadow (This creature can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUTHI_MARAUDER,
        "Dauthi Marauder",
        "{2}{B}",
        &["Dauthi", "Minion"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
}
