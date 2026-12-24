use crate::helpers::*;
use crate::ids::SKYRIDER_PATROL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Skyrider Patrol: Flying
// At the beginning of combat on your turn, you may pay {G}{U}. When you do, put a +1/+1 counter on another target creature you control, and that creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYRIDER_PATROL,
        "Skyrider Patrol",
        "{2}{G}{U}",
        &["Elf", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            // Rule 603.12: the target is chosen when the reflexive ability
            // triggers, after paying.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}{U}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature().you_control().other()],
                    effect: Box::new(Effect::seq(vec![
                        plus_counter(0),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {G}{U}. When you do, put a +1/+1 counter on another target creature you control, and that creature gains flying until end of turn."),
    )
}
