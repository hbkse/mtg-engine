use crate::ids::STEAL_ARTIFACT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Steal Artifact: Enchant artifact
// You control enchanted artifact.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STEAL_ARTIFACT,
        "Steal Artifact",
        "{2}{U}{U}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
