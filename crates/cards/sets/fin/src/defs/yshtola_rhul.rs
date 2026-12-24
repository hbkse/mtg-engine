use crate::helpers::*;
use crate::ids::YSHTOLA_RHUL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Y'shtola Rhul: At the beginning of your end step, exile target creature you control, then return it to the battlefield under its owner's control. Then if it's the first end step of the turn, there is an additional end step after this step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YSHTOLA_RHUL,
        "Y'shtola Rhul",
        "{4}{U}{U}",
        &["Cat", "Druid"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
                // Rule 500.8: an additional end step after this step.
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::count_this_turn(
                            EventFilter::new(EventKind::StepBegan)
                                .with(EventPredicate::Step(Step::End)),
                        ),
                        n: 1,
                    },
                    Effect::additional_step(Step::End),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, exile target creature you control, then return it to the battlefield under its owner's control. Then if it's the first end step of the turn, there is an additional end step after this step."),
    )
}
