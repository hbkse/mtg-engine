use crate::ids::YOUTHFUL_KNIGHT;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;

// Youthful Knight: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOUTHFUL_KNIGHT,
        "Youthful Knight",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_keywords(&[FirstStrike])
}
