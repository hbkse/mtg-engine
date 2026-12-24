use crate::helpers::*;
use crate::ids::SOMBER_HOVERGUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Somber Hoverguard: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOMBER_HOVERGUARD,
        "Somber Hoverguard",
        "{5}{U}",
        &["Drone"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Affinity(artifact()))
}
