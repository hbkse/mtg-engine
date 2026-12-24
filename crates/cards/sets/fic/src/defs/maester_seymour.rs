use crate::helpers::*;
use crate::ids::MAESTER_SEYMOUR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Maester Seymour: At the beginning of combat on your turn, put a number of +1/+1 counters equal to Maester Seymour's power on another target creature you control.
// {3}{G}{G}: Monstrosity X, where X is the number of counters among creatures you control. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAESTER_SEYMOUR,
        "Maester Seymour",
        "{2}{G}",
        &["Human", "Elf", "Cleric"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control().other()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                // Rule 608.2h: as it last existed if it has left.
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("At the beginning of combat on your turn, put a number of +1/+1 counters equal to Maester Seymour's power on another target creature you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}{G}")],
            vec![],
            Effect::Monstrosity {
                what: Objects::This,
                // Counters of every kind.
                n: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::TotalCountersOfAllKinds,
                },
            },
        )
        .with_text("{3}{G}{G}: Monstrosity X, where X is the number of counters among creatures you control."),
    )
}
