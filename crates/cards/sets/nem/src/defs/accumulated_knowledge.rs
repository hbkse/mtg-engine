use crate::helpers::*;
use crate::ids::ACCUMULATED_KNOWLEDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Accumulated Knowledge: Draw a card, then draw cards equal to the number of cards named Accumulated Knowledge in all graveyards.
pub fn card() -> CardDefinition {
    // Counted as it resolves: this spell is still on the stack.
    CardDefinition::instant(ACCUMULATED_KNOWLEDGE, "Accumulated Knowledge", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(ObjectFilter::card_in_graveyard().named("Accumulated Knowledge")),
            },
        ]),
    )
}
