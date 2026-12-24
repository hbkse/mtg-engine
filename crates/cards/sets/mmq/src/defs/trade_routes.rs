use crate::helpers::*;
use crate::ids::TRADE_ROUTES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Trade Routes: {1}: Return target land you control to its owner's hand.
// {1}, Discard a land card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRADE_ROUTES, "Trade Routes", "{1}{U}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![land_you_control()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{1}: Return target land you control to its owner's hand."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Land)),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, Discard a land card: Draw a card."),
        )
}
