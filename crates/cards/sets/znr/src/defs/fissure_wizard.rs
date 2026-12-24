use crate::ids::FISSURE_WIZARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Fissure Wizard: When this creature enters, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FISSURE_WIZARD,
        "Fissure Wizard",
        "{1}{R}",
        &["Goblin", "Wizard"],
        2,
        1,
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
