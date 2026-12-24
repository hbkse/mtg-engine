use crate::helpers::*;
use crate::ids::REYHAN_LAST_OF_THE_ABZAN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Reyhan, Last of the Abzan: Reyhan enters with three +1/+1 counters on it.
// Whenever a creature you control dies or is put into the command zone, if it had one or more +1/+1 counters on it, you may put that many +1/+1 counters on target creature.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    // Rule 603.10a: the counters it had as it last existed.
    let had = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(
        REYHAN_LAST_OF_THE_ABZAN,
        "Reyhan, Last of the Abzan",
        "{1}{B}{G}",
        &["Human", "Warrior"],
        0,
        0,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::AnyOf(vec![
                Trigger::dies(creatures_you_control()),
                Trigger::On(
                    EventFilter::leaves_battlefield(creatures_you_control())
                        .to(FilterZone::Command),
                ),
            ]),
            Condition::AmountAtLeast {
                amount: had(),
                n: 1,
            },
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: had(),
                }),
            },
        )
        .with_text(
            "Whenever a creature you control dies or is put into the command zone, if it had one or more +1/+1 counters on it, you may put that many +1/+1 counters on target creature.",
        ),
    )
}
