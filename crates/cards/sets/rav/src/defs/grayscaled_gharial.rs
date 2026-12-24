use crate::ids::GRAYSCALED_GHARIAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Grayscaled Gharial: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAYSCALED_GHARIAL,
        "Grayscaled Gharial",
        "{U}",
        &["Crocodile"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Islandwalk])
}
