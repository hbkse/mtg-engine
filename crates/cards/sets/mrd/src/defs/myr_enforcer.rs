use crate::helpers::*;
use crate::ids::MYR_ENFORCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Myr Enforcer: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_ENFORCER, "Myr Enforcer", "{7}", &["Myr"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Affinity(artifact()))
}
