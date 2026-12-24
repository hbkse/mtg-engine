use crate::ids::DISCERNING_PEDDLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Discerning Peddler: When this creature enters, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCERNING_PEDDLER,
        "Discerning Peddler",
        "{1}{R}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        })
        .with_text("When this creature enters, you may discard a card. If you do, draw a card."),
    )
}
