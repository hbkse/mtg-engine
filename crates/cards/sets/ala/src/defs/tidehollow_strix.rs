use crate::ids::TIDEHOLLOW_STRIX;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Tidehollow Strix: Flying
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDEHOLLOW_STRIX,
        "Tidehollow Strix",
        "{U}{B}",
        &["Bird"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
}
