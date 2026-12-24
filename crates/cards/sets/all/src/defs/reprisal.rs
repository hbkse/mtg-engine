use crate::ids::REPRISAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reprisal: Destroy target creature with power 4 or greater. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPRISAL, "Reprisal", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
