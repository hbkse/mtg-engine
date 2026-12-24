use crate::ids::GORING_WARPLOW;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::{CardDefinition, CardType};

// Goring Warplow: Prototype {1}{B} — 1/1 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORING_WARPLOW,
        "Goring Warplow",
        "{6}",
        &["Construct"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{1}{B}", 1, 1)
    .with_keywords(&[Deathtouch])
}
