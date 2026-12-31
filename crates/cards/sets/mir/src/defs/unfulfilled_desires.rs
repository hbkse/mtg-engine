use crate::helpers::*;
use crate::ids::UNFULFILLED_DESIRES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Unfulfilled Desires: {1}, Pay 1 life: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNFULFILLED_DESIRES, "Unfulfilled Desires", "{1}{U}{B}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::PayLife(1)],
                vec![],
                draw_then_discard(1, 1),
            )
            .with_text("{1}, Pay 1 life: Draw a card, then discard a card."),
        )
}
