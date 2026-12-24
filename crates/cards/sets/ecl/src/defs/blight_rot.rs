use crate::helpers::*;
use crate::ids::BLIGHT_ROT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Blight Rot: Put four -1/-1 counters on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLIGHT_ROT, "Blight Rot", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 4),
    )
}
