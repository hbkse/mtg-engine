use crate::helpers::*;
use crate::ids::PANTHER_ROBOT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};

// Panther Robot: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Reach, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PANTHER_ROBOT,
        "Panther Robot",
        "{10}",
        &["Cat", "Robot"],
        8,
        8,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Affinity(artifact()))
    .with_keywords(&[Reach, Trample])
}
