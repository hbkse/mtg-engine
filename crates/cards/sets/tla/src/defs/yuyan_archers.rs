use crate::ids::YUYAN_ARCHERS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Yuyan Archers: Reach
// When this creature enters, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YUYAN_ARCHERS,
        "Yuyan Archers",
        "{1}{R}",
        &["Human", "Archer"],
        3,
        1,
    )
    .with_keywords(&[Reach])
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
