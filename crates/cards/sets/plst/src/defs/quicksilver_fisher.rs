use crate::helpers::*;
use crate::ids::QUICKSILVER_FISHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Quicksilver Fisher: Flying
// When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKSILVER_FISHER,
        "Quicksilver Fisher",
        "{3}{U}{U}",
        &["Phyrexian", "Drake"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(draw_then_discard(1, 1))
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
}
