use crate::ids::ASCENDED_LAWMAGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Ascended Lawmage: Flying
// Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASCENDED_LAWMAGE,
        "Ascended Lawmage",
        "{2}{W}{U}",
        &["Vedalken", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Hexproof])
}
