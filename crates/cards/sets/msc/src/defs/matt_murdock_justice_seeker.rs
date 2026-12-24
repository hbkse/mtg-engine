use crate::helpers::*;
use crate::ids::MATT_MURDOCK_JUSTICE_SEEKER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Matt Murdock, Justice Seeker: At the beginning of combat on your turn, you may pay {1}. When you do, put a +1/+1 counter on target creature you control.
// Each creature you control with a counter on it has ward {1}. (Whenever it becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MATT_MURDOCK_JUSTICE_SEEKER,
        "Matt Murdock, Justice Seeker",
        "{1}{W}",
        &["Human", "Advisor", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rule 603.12: a reflexive trigger, its target chosen once paid.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature().you_control()],
                    effect: Box::new(plus_counter(0)),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {1}. When you do, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_any_counter(),
        ability: Box::new(Ability::ward("{1}", 0)),
    }))
}
