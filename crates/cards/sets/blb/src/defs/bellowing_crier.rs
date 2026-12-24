use crate::helpers::*;
use crate::ids::BELLOWING_CRIER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Bellowing Crier: When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLOWING_CRIER,
        "Bellowing Crier",
        "{1}{U}",
        &["Frog", "Advisor"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(loot())
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
}
