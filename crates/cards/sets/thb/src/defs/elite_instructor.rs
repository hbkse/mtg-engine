use crate::helpers::*;
use crate::ids::ELITE_INSTRUCTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Elite Instructor: When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_INSTRUCTOR,
        "Elite Instructor",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(loot())
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
}
