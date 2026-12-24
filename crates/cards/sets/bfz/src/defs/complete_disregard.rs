use crate::ids::COMPLETE_DISREGARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Complete Disregard: Devoid (This card has no color.)
// Exile target creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMPLETE_DISREGARD, "Complete Disregard", "{2}{B}")
        .devoid()
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().max_power(3))],
            Effect::exile(Objects::Target(0)),
        )
}
