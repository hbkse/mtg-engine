use crate::ids::FASTING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Fasting: At the beginning of your upkeep, put a hunger counter on this enchantment. Then destroy this enchantment if it has five or more hunger counters on it.
// If you would begin your draw step, you may skip that step instead. If you do, you gain 2 life.
// When you draw a card, destroy this enchantment.
pub fn card() -> CardDefinition {
    {
        let hunger = || mtg_engine_core::object::CounterKind::Named("hunger".into());
        CardDefinition::enchantment(FASTING, "Fasting", "{W}")
            .with_ability(
                Ability::triggered(
                    Trigger::step_begins(mtg_engine_core::turn::Step::Upkeep, mtg_engine_core::ability::Who::You),
                    vec![],
                    Effect::seq(vec![
                        Effect::PutCounters {
                            on: Objects::This,
                            counter: hunger(),
                            count: Amount::Fixed(1),
                        },
                        Effect::when(
                            mtg_engine_core::effect::Condition::AmountAtLeast {
                                amount: Amount::Quantity {
                                    of: Objects::This,
                                    what: mtg_engine_core::effect::Quantity::Counters(hunger()),
                                },
                                n: 5,
                            },
                            Effect::Destroy(Objects::This),
                        ),
                    ]),
                )
                .with_text("At the beginning of your upkeep, put a hunger counter on this enchantment. Then destroy this enchantment if it has five or more hunger counters on it."),
            )
            // Rule 614.10b: the life gain is the first thing that
            // happens in the step after the skipped draw step.
            .with_ability(Ability::Static(StaticAbility::MaySkipStep {
                step: mtg_engine_core::turn::Step::Draw,
                then: Box::new(Effect::gain_life(2)),
            }))
            .with_ability(
                Ability::triggered(
                    Trigger::draws(mtg_engine_core::ability::Who::You, None),
                    vec![],
                    Effect::Destroy(Objects::This),
                )
                .with_text("When you draw a card, destroy this enchantment."),
            )
    }
}
