use crate::helpers::*;
use crate::ids::MARTYR_OF_SANDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Martyr of Sands: {1}, Reveal X white cards from your hand, Sacrifice this creature: You gain three times X life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARTYR_OF_SANDS, "Martyr of Sands", "{W}", &["Human", "Cleric"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    // Rule 107.3a: X is the number of cards revealed.
                    Cost::reveal_x_cards(ObjectFilter::card_in_hand().you_own().color(Color::White)),
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(Box::new(Amount::X), 3),
                },
            )
            .with_text("{1}, Reveal X white cards from your hand, Sacrifice this creature: You gain three times X life."),
        )
}
