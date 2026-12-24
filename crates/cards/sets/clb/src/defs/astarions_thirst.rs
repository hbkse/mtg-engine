use crate::helpers::*;
use crate::ids::ASTARIONS_THIRST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Astarion's Thirst: Exile target creature. Put X +1/+1 counters on a commander creature you control, where X is the power of the creature exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASTARIONS_THIRST, "Astarion's Thirst", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::choose_objects(
                PlayerRef::Controller,
                creatures_you_control().commander(),
                1,
            )
            .named("commander"),
            // Rule 608.2h: its power as it last existed on the battlefield;
            // nothing if no creature was exiled.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("exiled"),
                    n: 1,
                },
                Effect::PutCounters {
                    on: Objects::named("commander"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ),
        ]),
    )
}
