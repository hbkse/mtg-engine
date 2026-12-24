use crate::helpers::*;
use crate::ids::MAGMATIC_SPRINTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Magmatic Sprinter: Haste
// When this creature enters, put two oil counters on target artifact or creature you control.
// At the beginning of your end step, return this creature to its owner's hand unless you remove two oil counters from it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGMATIC_SPRINTER,
        "Magmatic Sprinter",
        "{2}{R}",
        &["Phyrexian", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_creature().you_control())],
            put_counters(Objects::Target(0), oil(), 2),
        )
        .with_text("When this creature enters, put two oil counters on target artifact or creature you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            // Rule 118.3: it can't remove two counters it doesn't have.
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(oil()),
                    },
                    n: 2,
                },
                Effect::ChoiceOf(vec![
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: oil(),
                        count: Amount::Fixed(2),
                    },
                    Effect::ReturnToHand(Objects::This),
                ]),
                Effect::ReturnToHand(Objects::This),
            ),
        )
        .with_text("At the beginning of your end step, return this creature to its owner's hand unless you remove two oil counters from it."),
    )
}
