use crate::ids::WALL_OF_DENIAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wall of Denial: Defender, flying
// Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_DENIAL,
        "Wall of Denial",
        "{1}{W}{U}",
        &["Wall"],
        0,
        8,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying, Keyword::Shroud])
}
