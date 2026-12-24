use crate::ids::BENTHIC_BEHEMOTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Benthic Behemoth: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENTHIC_BEHEMOTH,
        "Benthic Behemoth",
        "{5}{U}{U}{U}",
        &["Serpent"],
        7,
        6,
    )
    .with_keywords(&[Keyword::Islandwalk])
}
