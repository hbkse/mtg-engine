use crate::ids::AZRA_BLADESEEKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Azra Bladeseeker: When this creature enters, each player on your team may discard a card, then each player who discarded a card this way draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZRA_BLADESEEKER,
        "Azra Bladeseeker",
        "{2}{R}",
        &["Azra", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        })
        .with_text("When this creature enters, each player on your team may discard a card, then each player who discarded a card this way draws a card."),
    )
}
