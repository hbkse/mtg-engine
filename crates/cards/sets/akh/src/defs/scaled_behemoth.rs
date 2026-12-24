use crate::ids::SCALED_BEHEMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Scaled Behemoth: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCALED_BEHEMOTH,
        "Scaled Behemoth",
        "{4}{G}{G}",
        &["Crocodile"],
        6,
        7,
    )
    .with_keywords(&[Keyword::Hexproof])
}
