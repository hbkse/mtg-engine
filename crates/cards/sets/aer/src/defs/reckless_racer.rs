use crate::ids::RECKLESS_RACER;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Reckless Racer: First strike
// Whenever this creature becomes tapped, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_RACER,
        "Reckless Racer",
        "{2}{R}",
        &["Human", "Pilot"],
        2,
        3,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature becomes tapped, you may discard a card. If you do, draw a card."),
    )
}
