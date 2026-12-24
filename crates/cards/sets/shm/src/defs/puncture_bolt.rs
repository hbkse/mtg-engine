use crate::helpers::*;
use crate::ids::PUNCTURE_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Puncture Bolt: Puncture Bolt deals 1 damage to target creature. Put a -1/-1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUNCTURE_BOLT, "Puncture Bolt", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(1, 0),
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        ]),
    )
}
