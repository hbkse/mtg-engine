use crate::helpers::*;
use crate::ids::SCREECHING_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;

// Screeching Drake: Flying
// When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREECHING_DRAKE,
        "Screeching Drake",
        "{3}{U}",
        &["Drake"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], loot())
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
}
