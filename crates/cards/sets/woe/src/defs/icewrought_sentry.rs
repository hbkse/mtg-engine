use crate::helpers::*;
use crate::ids::ICEWROUGHT_SENTRY;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Icewrought Sentry: Vigilance
// Whenever this creature attacks, you may pay {1}{U}. When you do, tap target creature an opponent controls.
// Whenever you tap an untapped creature an opponent controls, this creature gets +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICEWROUGHT_SENTRY,
        "Icewrought Sentry",
        "{2}{U}",
        &["Elemental", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 603.12: a reflexive trigger, its target chosen as it's
            // put on the stack.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{U}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                    effect: Box::new(Effect::Tap(Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {1}{U}. When you do, tap target creature an opponent controls."),
    )
    // Rule 701.26a: "you tap" is the player who tapped it.
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Tapped)
                    .object(ObjectFilter::creature().opponent_controls())
                    .with(EventPredicate::CauseControlledBy(Who::You)),
            ),
            vec![],
            Effect::pump_self(2, 1),
        )
        .with_text("Whenever you tap an untapped creature an opponent controls, this creature gets +2/+1 until end of turn."),
    )
}
