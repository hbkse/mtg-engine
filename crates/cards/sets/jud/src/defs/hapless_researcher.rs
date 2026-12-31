use crate::helpers::*;
use crate::ids::HAPLESS_RESEARCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Hapless Researcher: Sacrifice this creature: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAPLESS_RESEARCHER,
        "Hapless Researcher",
        "{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![Cost::SacrificeThis], vec![], draw_then_discard(1, 1))
            .with_text("Sacrifice this creature: Draw a card, then discard a card."),
    )
}
