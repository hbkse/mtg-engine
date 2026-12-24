use crate::ids::AVEN_FLEETWING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Aven Fleetwing: Flying
// Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_FLEETWING,
        "Aven Fleetwing",
        "{3}{U}",
        &["Bird", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Hexproof])
}
