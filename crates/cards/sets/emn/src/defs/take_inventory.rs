use crate::helpers::*;
use crate::ids::TAKE_INVENTORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Take Inventory: Draw a card, then draw cards equal to the number of cards named Take Inventory in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TAKE_INVENTORY, "Take Inventory", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .named("Take Inventory"),
                ),
            },
        ]),
    )
}
