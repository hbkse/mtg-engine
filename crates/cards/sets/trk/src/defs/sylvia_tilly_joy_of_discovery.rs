use crate::helpers::*;
use crate::ids::SYLVIA_TILLY_JOY_OF_DISCOVERY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Sylvia Tilly, Joy of Discovery: When Sylvia Tilly enters, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// At the beginning of combat on your turn, you may pay {1} and exile a card from your graveyard. When you do, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVIA_TILLY_JOY_OF_DISCOVERY,
        "Sylvia Tilly, Joy of Discovery",
        "{2}{G}",
        &["Human", "Scientist", "Artificer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::surveil(2)).with_text("When Sylvia Tilly enters, surveil 2."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAndExileFromGraveyard {
                    mana: cost("{1}"),
                    count: 1,
                },
                // Rule 603.12: a reflexive trigger.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(plus_counter(0)),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {1} and exile a card from your graveyard. When you do, put a +1/+1 counter on target creature."),
    )
}
