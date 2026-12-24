use crate::helpers::*;
use crate::ids::SARULF_REALM_EATER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Sarulf, Realm Eater: Whenever a permanent an opponent controls is put into a graveyard from the battlefield, put a +1/+1 counter on Sarulf.
// At the beginning of your upkeep, if Sarulf has one or more +1/+1 counters on it, you may remove all of them. If you do, exile each other nonland permanent with mana value less than or equal to the number of counters removed this way.
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(
        SARULF_REALM_EATER,
        "Sarulf, Realm Eater",
        "{1}{B}{G}",
        &["Wolf"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().opponent_controls(),
                FilterZone::Battlefield,
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever a permanent an opponent controls is put into a graveyard from the battlefield, put a +1/+1 counter on Sarulf."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::You),
            Condition::AmountAtLeast {
                amount: counters(),
                n: 1,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: counters(),
                    }.named("counters"),
                    // "If you do": only if counters were removed.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("counters"),
                            n: 1,
                        },
                        Effect::exile(Objects::Matching(
                            ObjectFilter::permanent()
                                .not_type(CardType::Land)
                                .other()
                                .max_mana_value_amount(Amount::named("counters")),
                        )),
                    ),
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, if Sarulf has one or more +1/+1 counters on it, you may remove all of them. If you do, exile each other nonland permanent with mana value less than or equal to the number of counters removed this way."),
    )
}
