use crate::helpers::*;
use crate::ids::SAB_SUNEN_LUXA_EMBODIED;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Sab-Sunen, Luxa Embodied: Reach, trample, indestructible
// Sab-Sunen can't attack or block unless it has an even number of counters on it. (Zero is even.)
// At the beginning of your first main phase, put a +1/+1 counter on Sab-Sunen. Then if it has an odd number of counters on it, draw two cards.
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::TotalCounters,
    };
    // Even: the total minus twice half of it (rounded down) is 0.
    let even = || Condition::AmountEquals {
        amount: Amount::Minus(
            Box::new(counters()),
            Box::new(Amount::Scaled(
                Box::new(Amount::DividedBy {
                    of: Box::new(counters()),
                    divisor: 2,
                    round_up: false,
                }),
                2,
            )),
        ),
        n: 0,
    };
    CardDefinition::creature(
        SAB_SUNEN_LUXA_EMBODIED,
        "Sab-Sunen, Luxa Embodied",
        "{3}{G}{U}",
        &["God"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Trample, Keyword::Indestructible])
    .with_ability(self_static(
        Condition::Not(Box::new(even())),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                Effect::when(Condition::Not(Box::new(even())), Effect::draw(2)),
            ]),
        )
        .with_text("At the beginning of your first main phase, put a +1/+1 counter on Sab-Sunen. Then if it has an odd number of counters on it, draw two cards."),
    )
}
