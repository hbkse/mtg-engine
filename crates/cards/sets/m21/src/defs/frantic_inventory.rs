use crate::helpers::*;
use crate::ids::FRANTIC_INVENTORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Frantic Inventory: Draw a card, then draw cards equal to the number of cards named Frantic Inventory in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRANTIC_INVENTORY, "Frantic Inventory", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .named("Frantic Inventory"),
                ),
            },
        ]),
    )
}
