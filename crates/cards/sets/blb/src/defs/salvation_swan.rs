use crate::ids::SALVATION_SWAN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Salvation Swan: Flash
// Flying
// Whenever this creature or another Bird you control enters, exile up to one target creature you control without flying. Return it to the battlefield under its owner's control with a flying counter on it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALVATION_SWAN,
        "Salvation Swan",
        "{3}{W}",
        &["Bird", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            // "This creature" triggers it whatever its creature types.
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Bird"),
            ])),
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().without_keyword(Flying),
            )
            .optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // "It": the target, as the card it became in exile (603.7c).
                Effect::Delayed {
                    at: DelayedAt::NextEndStep,
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![(CounterKind::Named("flying".to_string()), Amount::Fixed(1))],
                    }),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("Whenever this creature or another Bird you control enters, exile up to one target creature you control without flying. Return it to the battlefield under its owner's control with a flying counter on it at the beginning of the next end step."),
    )
}
