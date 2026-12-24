use crate::helpers::*;
use crate::ids::FROGMYR_ENFORCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Frogmyr Enforcer: Prototype {3}{R} — 2/2 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROGMYR_ENFORCER,
        "Frogmyr Enforcer",
        "{7}",
        &["Frog", "Myr"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{3}{R}", 2, 2)
    .with_ability(Ability::Affinity(artifact()))
}
