use crate::helpers::*;
use crate::ids::FERAL_CONTEST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Feral Contest: Put a +1/+1 counter on target creature you control. Another target creature blocks it this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FERAL_CONTEST, "Feral Contest", "{3}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().different_from_target(0),
        ],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            Effect::must_block(Objects::Target(1), Objects::TargetAsChosen(0)),
        ]),
    )
}
