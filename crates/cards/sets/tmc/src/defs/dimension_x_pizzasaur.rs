use crate::helpers::*;
use crate::ids::DIMENSION_X_PIZZASAUR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dimension X Pizzasaur: When this creature enters, put two +1/+1 counters on target creature. When you do, destroy up to one target creature with mana value less than or equal to the number of counters among permanents you control.
// {2}, {T}, Sacrifice this creature: You gain 3 life and each opponent loses 3 life.
pub fn card() -> CardDefinition {
    // Rule 122.1: counters of every kind, on any permanent you control.
    let counters = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control()),
        what: Aggregate::TotalCountersOfAllKinds,
    };
    CardDefinition::creature(DIMENSION_X_PIZZASAUR, "Dimension X Pizzasaur", "{3}{B}", &["Food", "Alien", "Mutant"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2).named("put"),
                    // Rule 603.12: only if counters were put on it.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("put"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![
                                TargetSpec::object(
                                    ObjectFilter::creature().max_mana_value_amount(counters),
                                )
                                .optional(),
                            ],
                            effect: Box::new(Effect::Destroy(Objects::Target(0))),
                        },
                    ),
                ]),
            )
            .with_text("When this creature enters, put two +1/+1 counters on target creature. When you do, destroy up to one target creature with mana value less than or equal to the number of counters among permanents you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::gain_life(3),
                    lose(3, PlayerRef::EachOpponent),
                ]),
            )
            .with_text("{2}, {T}, Sacrifice this creature: You gain 3 life and each opponent loses 3 life."),
        )
}
