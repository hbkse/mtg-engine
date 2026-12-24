use crate::helpers::*;
use crate::ids::WHISKERQUILL_SCRIBE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Whiskerquill Scribe: Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHISKERQUILL_SCRIBE,
        "Whiskerquill Scribe",
        "{1}{R}",
        &["Mouse", "Citizen"],
        2,
        2,
    )
    .with_ability(valiant(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        },
        "Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, you may discard a card. If you do, draw a card.",
    ))
}
