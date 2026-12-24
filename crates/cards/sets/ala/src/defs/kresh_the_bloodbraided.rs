use crate::ids::KRESH_THE_BLOODBRAIDED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kresh the Bloodbraided: Whenever another creature dies, you may put X +1/+1 counters on Kresh, where X is that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRESH_THE_BLOODBRAIDED,
        "Kresh the Bloodbraided",
        "{2}{B}{R}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    // Rule 608.2h: its power as it last existed.
                    count: Amount::Aggregate {
                        over: Objects::Triggering,
                        what: Aggregate::TotalPowerAsLastExisted,
                    },
                }),
            },
        )
        .with_text("Whenever another creature dies, you may put X +1/+1 counters on Kresh, where X is that creature's power."),
    )
}
