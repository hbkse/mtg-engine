use crate::helpers::*;
use crate::ids::AZORIUS_SKYGUARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Azorius Skyguard: Flying, first strike
// Creatures your opponents control get -1/-0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZORIUS_SKYGUARD,
        "Azorius Skyguard",
        "{4}{W}{U}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
    .with_ability(Ability::anthem(opponents_creatures(), -1, 0))
}
