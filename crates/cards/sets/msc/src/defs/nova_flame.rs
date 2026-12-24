use crate::helpers::*;
use crate::ids::NOVA_FLAME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nova Flame: Put X +1/+1 counters on target creature you control. It deals damage equal to its power to each other creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NOVA_FLAME, "Nova Flame", "{X}{2}{R}{R}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::X,
            },
            deals_its(
                0,
                DamageTo::Each(ObjectFilter::creature().other_than_target(0)),
                Quantity::Power,
            ),
        ]),
    )
}
