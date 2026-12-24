use crate::helpers::*;
use crate::ids::FROGMITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Frogmite: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FROGMITE, "Frogmite", "{4}", &["Frog"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Affinity(artifact()))
}
