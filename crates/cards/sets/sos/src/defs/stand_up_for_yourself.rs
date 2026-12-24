use crate::ids::STAND_UP_FOR_YOURSELF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stand Up for Yourself: Destroy target creature with power 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STAND_UP_FOR_YOURSELF, "Stand Up for Yourself", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(3))],
        Effect::Destroy(Objects::Target(0)),
    )
}
