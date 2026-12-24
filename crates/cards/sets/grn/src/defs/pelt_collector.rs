use crate::helpers::*;
use crate::ids::PELT_COLLECTOR;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Pelt Collector: Whenever another creature you control enters or dies, if that creature's power is greater than this creature's, put a +1/+1 counter on this creature.
// As long as this creature has three or more +1/+1 counters on it, it has trample.
pub fn card() -> CardDefinition {
    let this_power_plus_one = || {
        Box::new(Amount::Plus(
            Box::new(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            }),
            1,
        ))
    };
    // Rule 603.4: checked as it triggers and again as it resolves; the
    // creature is judged (a dead one as it last existed).
    let greater = Condition::Matches {
        what: Objects::Triggering,
        filter: ObjectFilter::creature().with(Predicate::PowerAmount {
            min: Some(this_power_plus_one()),
            max: None,
        }),
    };
    CardDefinition::creature(PELT_COLLECTOR, "Pelt Collector", "{G}", &["Elf", "Warrior"], 1, 1)
        .with_ability(
            Ability::triggered_if(
                Trigger::AnyOf(vec![
                    another_creature_enters(),
                    Trigger::dies(creatures_you_control().other()),
                ]),
                greater,
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Whenever another creature you control enters or dies, if that creature's power is greater than this creature's, put a +1/+1 counter on this creature."),
        )
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
                n: 3,
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Trample)),
            },
        ))
}
