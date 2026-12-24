use crate::helpers::*;
use crate::ids::THE_SACKVILLE_BAGGINSES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Sackville-Bagginses: When The Sackville-Bagginses enter, you may sacrifice another creature or artifact. If you do, draw a card and create a Treasure token.
// Whenever you sacrifice a token, target opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_SACKVILLE_BAGGINSES,
        "The Sackville-Bagginses",
        "{1}{B}",
        &["Halfling", "Citizen"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: artifact_or_creature().you_control().other(),
            },
            then: Some(Box::new(Effect::seq(vec![
                Effect::draw(1),
                Effect::create_tokens(token("hob", token_ids::TREASURE), 1),
            ]))),
            otherwise: None,
        })
        .with_text("When The Sackville-Bagginses enter, you may sacrifice another creature or artifact. If you do, draw a card and create a Treasure token."),
    )
    // Rule 701.21a: the sacrificed permanent as it last existed.
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::permanent().token(true)),
            ),
            vec![TargetSpec::opponent()],
            lose(1, PlayerRef::Target(0)),
        )
        .with_text("Whenever you sacrifice a token, target opponent loses 1 life."),
    )
}
