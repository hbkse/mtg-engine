use crate::helpers::*;
use crate::ids::SKY_EEL_SCHOOL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sky-Eel School: Flying
// When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKY_EEL_SCHOOL,
        "Sky-Eel School",
        "{3}{U}{U}",
        &["Fish"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(draw_then_discard(1, 1))
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
}
