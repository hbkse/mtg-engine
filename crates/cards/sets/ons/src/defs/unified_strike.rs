use crate::helpers::*;
use crate::ids::UNIFIED_STRIKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unified Strike: Exile target attacking creature if its power is less than or equal to the number of Soldiers on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNIFIED_STRIKE, "Unified Strike", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().max_power_amount(number_of("Soldier")),
            },
            Effect::exile(Objects::Target(0)),
        ),
    )
}
