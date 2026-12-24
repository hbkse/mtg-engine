use crate::helpers::*;
use crate::ids::MANA_SCULPT;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Mana Sculpt: Counter target spell. If you control a Wizard, add an amount of {C} equal to the amount of mana spent to cast that spell at the beginning of your next main phase.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MANA_SCULPT, "Mana Sculpt", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent().subtype("Wizard").you_control(),
                        ),
                        what: Aggregate::Count,
                    },
                    n: 1,
                },
                Effect::seq(vec![
                    // The countered spell as it last existed (608.2h).
                    Effect::SetX(mana_spent_on(Objects::Target(0))),
                    Effect::Delayed {
                        at: DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                            Trigger::step_begins(Step::PrecombatMain, Who::You),
                            Trigger::step_begins(Step::PostcombatMain, Who::You),
                        ]))),
                        effect: Box::new(Effect::produce(ManaProduce::ChoiceCounted {
                            options: vec![Colorless],
                            count: Amount::X,
                        })),
                        targets: vec![],
                        this_turn: false,
                    },
                ]),
            ),
        ]),
    )
}
