use crate::helpers::*;
use crate::ids::APOCALYPSE_HYDRA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Apocalypse Hydra: This creature enters with X +1/+1 counters on it. If X is 5 or more, it enters with an additional X +1/+1 counters on it.
// {1}{R}, Remove a +1/+1 counter from this creature: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APOCALYPSE_HYDRA,
        "Apocalypse Hydra",
        "{X}{R}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::IfElse {
            condition: Box::new(Condition::AmountAtLeast {
                amount: Amount::X,
                n: 5,
            }),
            then: Box::new(Amount::Scaled(Box::new(Amount::X), 2)),
            otherwise: Box::new(Amount::X),
        },
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 1,
                },
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text(
            "{1}{R}, Remove a +1/+1 counter from this creature: It deals 1 damage to any target.",
        ),
    )
}
