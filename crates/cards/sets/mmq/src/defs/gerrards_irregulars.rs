use crate::ids::GERRARDS_IRREGULARS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Gerrard's Irregulars: Trample, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GERRARDS_IRREGULARS,
        "Gerrard's Irregulars",
        "{4}{R}",
        &["Human", "Soldier"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
}
