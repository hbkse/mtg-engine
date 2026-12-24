use crate::helpers::*;
use crate::ids::SOLDIER_ON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Soldier On: Put two +1/+1 counters on target creature. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOLDIER_ON, "Soldier On", "{2}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
