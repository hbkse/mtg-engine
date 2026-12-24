use crate::helpers::*;
use crate::ids::BLOODRAGE_BRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Bloodrage Brawler: When this creature enters, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODRAGE_BRAWLER,
        "Bloodrage Brawler",
        "{1}{R}",
        &["Minotaur", "Warrior"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], discard(1))
            .with_text("When this creature enters, discard a card."),
    )
}
