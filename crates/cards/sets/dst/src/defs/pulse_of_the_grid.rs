use crate::helpers::*;
use crate::ids::PULSE_OF_THE_GRID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Pulse of the Grid: Draw two cards, then discard a card. Then if an opponent has more cards in hand than you, return Pulse of the Grid to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PULSE_OF_THE_GRID, "Pulse of the Grid", "{1}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            discard(1),
            pulse(
                count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent)),
                cards_in_your_hand(),
            ),
        ]),
    )
}
