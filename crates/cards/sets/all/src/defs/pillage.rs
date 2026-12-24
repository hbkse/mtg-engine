use crate::ids::PILLAGE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pillage: Destroy target artifact or land. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PILLAGE, "Pillage", "{1}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[Artifact, Land]),
        )],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
