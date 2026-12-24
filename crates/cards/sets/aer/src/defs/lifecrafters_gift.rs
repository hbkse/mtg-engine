use crate::helpers::*;
use crate::ids::LIFECRAFTERS_GIFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Lifecrafter's Gift: Put a +1/+1 counter on target creature, then put a +1/+1 counter on each creature you control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIFECRAFTERS_GIFT, "Lifecrafter's Gift", "{3}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one_counter(Objects::Target(0)),
            plus_one_counter_on(Objects::Matching(
                creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            )),
        ]),
    )
}
