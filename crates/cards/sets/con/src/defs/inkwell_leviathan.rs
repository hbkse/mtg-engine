use crate::ids::INKWELL_LEVIATHAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Inkwell Leviathan: Trample
// Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INKWELL_LEVIATHAN,
        "Inkwell Leviathan",
        "{7}{U}{U}",
        &["Leviathan"],
        7,
        11,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample, Keyword::Islandwalk, Keyword::Shroud])
}
