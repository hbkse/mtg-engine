use crate::helpers::discard;
use crate::ids::DIHADAS_PLOY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Dihada's Ploy: Draw two cards, then discard a card. You gain life equal to the number of cards you've discarded this turn.
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIHADAS_PLOY, "Dihada's Ploy", "{1}{U}{B}")
        .with_ability(Ability::jump_start())
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                discard(1),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::cards_discarded_this_turn(),
                },
            ]),
        )
}
