use crate::ids::CLOCKWORK_HYDRA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Clockwork Hydra: This creature enters with four +1/+1 counters on it.
// Whenever this creature attacks or blocks, remove a +1/+1 counter from it. If you do, it deals 1 damage to any target.
// {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOCKWORK_HYDRA, "Clockwork Hydra", "{5}", &["Hydra"], 0, 0)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(4),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![TargetSpec::any_target()],
                // "If you do": a counter can be removed only if there is one.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                        },
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                        },
                        Effect::damage(1, 0),
                    ]),
                ),
            )
            .with_text("Whenever this creature attacks or blocks, remove a +1/+1 counter from it. If you do, it deals 1 damage to any target."),
        )
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::plus_one_counters_on_self(1))
                .with_text("{T}: Put a +1/+1 counter on this creature."),
        )
}
