use crate::helpers::*;
use crate::ids::STUNNING_SHOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Stunning Shot: Put two +1/+1 counters on up to one target creature you control. Tap up to one target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STUNNING_SHOT, "Stunning Shot", "{1}{W}").spell(
        vec![
            TargetSpec::creature().you_control().optional(),
            TargetSpec::object(opponents_creature()).optional(),
        ],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
            tap_and_stun(Objects::Target(1)),
        ]),
    )
}
