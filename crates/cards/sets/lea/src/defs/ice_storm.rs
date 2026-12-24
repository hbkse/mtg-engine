use crate::ids::ICE_STORM;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ice Storm: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ICE_STORM, "Ice Storm", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(Land),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
