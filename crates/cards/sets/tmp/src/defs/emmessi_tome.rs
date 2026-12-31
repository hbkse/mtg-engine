use crate::helpers::*;
use crate::ids::EMMESSI_TOME;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Emmessi Tome: {5}, {T}: Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EMMESSI_TOME, "Emmessi Tome", "{4}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                draw_then_discard(2, 1),
            )
            .with_text("{5}, {T}: Draw two cards, then discard a card."),
        )
}
