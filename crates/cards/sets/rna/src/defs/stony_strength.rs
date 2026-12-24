use crate::helpers::*;
use crate::ids::STONY_STRENGTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Stony Strength: Put a +1/+1 counter on target creature you control. Untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STONY_STRENGTH, "Stony Strength", "{G}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
