use crate::helpers::*;
use crate::ids::INTI_SENESCHAL_OF_THE_SUN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inti, Seneschal of the Sun: Whenever you attack, you may discard a card. When you do, put a +1/+1 counter on target attacking creature. It gains trample until end of turn.
// Whenever you discard one or more cards, exile the top card of your library. You may play that card until your next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTI_SENESCHAL_OF_THE_SUN,
        "Inti, Seneschal of the Sun",
        "{1}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                    effect: Box::new(Effect::seq(vec![
                        plus_one_counter(Objects::Target(0)),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever you attack, you may discard a card. When you do, put a +1/+1 counter on target attacking creature. It gains trample until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::DiscardsOneOrMore { who: Who::You },
            vec![],
            may_play_top(1, None, PlayUntil::YourNextEndStep),
        )
        .with_text("Whenever you discard one or more cards, exile the top card of your library. You may play that card until your next end step."),
    )
}
