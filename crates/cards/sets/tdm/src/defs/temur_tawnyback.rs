use crate::helpers::*;
use crate::ids::TEMUR_TAWNYBACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Temur Tawnyback: When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMUR_TAWNYBACK,
        "Temur Tawnyback",
        "{2/G}{2/U}{2/R}",
        &["Beast"],
        4,
        3,
    )
    .with_ability(
        Ability::when_enters(draw_then_discard(1, 1))
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
}
