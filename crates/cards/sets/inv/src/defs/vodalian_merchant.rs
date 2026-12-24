use crate::helpers::*;
use crate::ids::VODALIAN_MERCHANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Vodalian Merchant: When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_MERCHANT,
        "Vodalian Merchant",
        "{1}{U}",
        &["Merfolk"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(loot())
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
}
