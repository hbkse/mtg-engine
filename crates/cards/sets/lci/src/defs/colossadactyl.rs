use crate::ids::COLOSSADACTYL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Colossadactyl: Reach, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLOSSADACTYL,
        "Colossadactyl",
        "{2}{G}{G}",
        &["Dinosaur"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
}
