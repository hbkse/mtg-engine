use crate::helpers::*;
use crate::ids::PLAGUE_BOILER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Plague Boiler: At the beginning of your upkeep, put a plague counter on this artifact.
// {1}{B}{G}: Put a plague counter on this artifact or remove a plague counter from it.
// When this artifact has three or more plague counters on it, sacrifice it. If you do, destroy all nonland permanents.
pub fn card() -> CardDefinition {
    let plague = || CounterKind::Named("plague".into());
    CardDefinition::artifact(PLAGUE_BOILER, "Plague Boiler", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, plague(), 1),
            )
            .with_text("At the beginning of your upkeep, put a plague counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{G}")],
                vec![],
                // Rule 608.2d: with no plague counter on it, removing one
                // can't be chosen.
                Effect::If {
                    condition: Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().with_counter(plague()),
                    },
                    then: Box::new(Effect::ChoiceOf(vec![
                        put_counters(Objects::This, plague(), 1),
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: plague(),
                            count: Amount::Fixed(1),
                        },
                    ])),
                    otherwise: Some(Box::new(put_counters(Objects::This, plague(), 1))),
                },
            )
            .with_text("{1}{B}{G}: Put a plague counter on this artifact or remove a plague counter from it."),
        )
        .with_ability(
            // Rule 603.8: a state trigger.
            Ability::triggered(
                Trigger::State(Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(plague()),
                    },
                    n: 3,
                }),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::Destroy(Objects::Matching(
                            ObjectFilter::permanent().not_type(CardType::Land),
                        )),
                    ),
                ]),
            )
            .with_text("When this artifact has three or more plague counters on it, sacrifice it. If you do, destroy all nonland permanents."),
        )
}
