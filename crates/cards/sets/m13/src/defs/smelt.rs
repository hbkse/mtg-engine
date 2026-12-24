use crate::ids::SMELT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smelt: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SMELT, "Smelt", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
