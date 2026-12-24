use crate::helpers::*;
use crate::ids::SCENT_OF_JASMINE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Scent of Jasmine: Reveal any number of white cards in your hand. You gain 2 life for each card revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCENT_OF_JASMINE, "Scent of Jasmine", "{W}").spell(
        vec![],
        Effect::seq(vec![
            reveal_any_number(cards_of(Color::White)),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(cards_revealed()), 2),
            },
        ]),
    )
}
