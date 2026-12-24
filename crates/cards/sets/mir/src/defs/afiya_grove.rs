use crate::ids::AFIYA_GROVE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Afiya Grove: This enchantment enters with three +1/+1 counters on it.
// At the beginning of your upkeep, move a +1/+1 counter from this enchantment onto target creature.
// When this enchantment has no +1/+1 counters on it, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AFIYA_GROVE, "Afiya Grove", "{1}{G}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::creature()],
                Effect::MoveCounters {
                    from: Objects::This,
                    to: Objects::Target(0),
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: Some(Amount::Fixed(1)),
                },
            )
            .with_text("At the beginning of your upkeep, move a +1/+1 counter from this enchantment onto target creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::AmountEquals {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                    n: 0,
                }),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text("When this enchantment has no +1/+1 counters on it, sacrifice it."),
        )
}
