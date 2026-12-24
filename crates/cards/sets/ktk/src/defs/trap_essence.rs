use crate::ids::TRAP_ESSENCE;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Trap Essence: Counter target creature spell. Put two +1/+1 counters on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRAP_ESSENCE, "Trap Essence", "{G}{U}{R}").spell(
        vec![
            TargetSpec::creature_spell(),
            TargetSpec::creature().up_to(Amount::Fixed(1)),
        ],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::PutCounters {
                on: Objects::Target(1),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        ]),
    )
}
