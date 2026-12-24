use crate::helpers::*;
use crate::ids::MERFOLK_LOOTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Merfolk Looter: {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_LOOTER,
        "Merfolk Looter",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], loot())
            .with_text("{T}: Draw a card, then discard a card."),
    )
}
