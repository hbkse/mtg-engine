use crate::ids::GAME_TRAIL_CHANGELING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Game-Trail Changeling: Changeling (This card is every creature type.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAME_TRAIL_CHANGELING,
        "Game-Trail Changeling",
        "{3}{G}{G}",
        &["Shapeshifter"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Trample])
}
