use crate::ids::SMITE_THE_MONSTROUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smite the Monstrous: Destroy target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SMITE_THE_MONSTROUS, "Smite the Monstrous", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::Destroy(Objects::Target(0)),
    )
}
