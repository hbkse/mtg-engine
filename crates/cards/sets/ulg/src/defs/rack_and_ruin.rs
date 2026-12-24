use crate::ids::RACK_AND_RUIN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rack and Ruin: Destroy two target artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RACK_AND_RUIN, "Rack and Ruin", "{2}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact)),
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                .different_from_target(0),
        ],
        Effect::Destroy(Objects::EachTarget),
    )
}
