use crate::ids::KODAMA_OF_THE_NORTH_TREE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kodama of the North Tree: Trample
// Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KODAMA_OF_THE_NORTH_TREE,
        "Kodama of the North Tree",
        "{2}{G}{G}{G}",
        &["Spirit"],
        6,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample, Keyword::Shroud])
}
