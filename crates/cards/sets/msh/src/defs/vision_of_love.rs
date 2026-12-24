use crate::ids::VISION_OF_LOVE;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Vision of Love: You may sacrifice an artifact or discard a card. If you do, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VISION_OF_LOVE, "Vision of Love", "{1}{R}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            // Rules 701.21a, 701.9a.
            cost: ResolutionCost::SacrificeOrDiscard {
                sacrifice: ObjectFilter::permanent().with_type(Artifact),
                discard: ObjectFilter::card_in_hand(),
            },
            then: Some(Box::new(Effect::draw(2))),
            otherwise: None,
        },
    )
}
