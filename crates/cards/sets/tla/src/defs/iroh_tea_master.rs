use crate::helpers::{count, create_ally, token};
use crate::ids::IROH_TEA_MASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Iroh, Tea Master: When Iroh enters, create a Food token.
// At the beginning of combat on your turn, you may have target opponent gain control of target permanent you control. When you do, create a 1/1 white Ally creature token. Put a +1/+1 counter on that token for each permanent you own that your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IROH_TEA_MASTER,
        "Iroh, Tea Master",
        "{1}{R}{W}",
        &["Human", "Citizen", "Ally"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("tla", token_ids::FOOD), 1),
        )
        .with_text("When Iroh enters, create a Food token."),
    )
    .with_ability(
        // Rule 603.12: "when you do" is a reflexive triggered ability.
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![
                TargetSpec::opponent(),
                TargetSpec::object(ObjectFilter::permanent()).you_control(),
            ],
            // Ruling: if the permanent is an illegal target on resolution, the
            // ability does nothing and you can't choose to give it away.
            Effect::when(Condition::Matches {
                what: Objects::Target(1),
                filter: ObjectFilter::permanent().you_control(),
            }, Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(1),
                        player: PlayerRef::Target(0),
                        until_end_of_turn: false,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::seq(vec![
                            create_ally(1).named("created"),
                            Effect::PutCounters {
                                on: Objects::named("created"),
                                counter: CounterKind::PlusOnePlusOne,
                                count: count(
                                    ObjectFilter::permanent().you_own().opponent_controls(),
                                ),
                            },
                        ])),
                    },
                ])),
            }),
        )
        .with_text("At the beginning of combat on your turn, you may have target opponent gain control of target permanent you control. When you do, create a 1/1 white Ally creature token. Put a +1/+1 counter on that token for each permanent you own that your opponents control."),
    )
}
