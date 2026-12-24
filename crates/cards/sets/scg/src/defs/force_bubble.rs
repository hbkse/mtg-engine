use crate::helpers::*;
use crate::ids::FORCE_BUBBLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::*;

// Force Bubble: If damage would be dealt to you, put that many depletion counters on this enchantment instead.
// When there are four or more depletion counters on this enchantment, sacrifice it.
// At the beginning of each end step, remove all depletion counters from this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORCE_BUBBLE, "Force Bubble", "{2}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(Who::You, None, None),
            instead: Instead::Effect(Box::new(Effect::PutCounters {
                on: Objects::This,
                counter: depletion(),
                count: Amount::EventAmount,
            })),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::AmountAtLeast {
                    amount: counters_on_this(depletion()),
                    n: 4,
                }),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When there are four or more depletion counters on this enchantment, sacrifice it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: depletion(),
                    count: counters_on_this(depletion()),
                },
            )
            .with_text("At the beginning of each end step, remove all depletion counters from this enchantment."),
        )
}
