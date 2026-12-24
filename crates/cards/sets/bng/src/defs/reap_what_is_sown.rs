use crate::helpers::*;
use crate::ids::REAP_WHAT_IS_SOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Reap What Is Sown: Put a +1/+1 counter on each of up to three target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REAP_WHAT_IS_SOWN, "Reap What Is Sown", "{1}{G}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        put_counters(Objects::EachTarget, CounterKind::PlusOnePlusOne, 1),
    )
}
