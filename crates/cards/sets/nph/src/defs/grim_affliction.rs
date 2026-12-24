use crate::helpers::*;
use crate::ids::GRIM_AFFLICTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Grim Affliction: Put a -1/-1 counter on target creature, then proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRIM_AFFLICTION, "Grim Affliction", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
            Effect::Proliferate,
        ]),
    )
}
