use crate::ids::DEMOLISH;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Demolish: Destroy target artifact or land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEMOLISH, "Demolish", "{3}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[Artifact, Land]),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
