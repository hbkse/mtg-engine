use crate::ids::SEGOVIAN_LEVIATHAN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Segovian Leviathan: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEGOVIAN_LEVIATHAN,
        "Segovian Leviathan",
        "{4}{U}",
        &["Leviathan"],
        3,
        3,
    )
    .with_keywords(&[Islandwalk])
}
