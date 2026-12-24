use crate::helpers::*;
use crate::ids::CLOISTERED_TELEPATH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Cloistered Telepath: Flash
// When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOISTERED_TELEPATH,
        "Cloistered Telepath",
        "{1}{U}",
        &["Talosian", "Advisor"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(loot())
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
}
