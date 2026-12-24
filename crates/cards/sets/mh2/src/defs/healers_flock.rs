use crate::ids::HEALERS_FLOCK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Healer's Flock: Flying, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEALERS_FLOCK,
        "Healer's Flock",
        "{W}{W}{W}",
        &["Bird"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
}
