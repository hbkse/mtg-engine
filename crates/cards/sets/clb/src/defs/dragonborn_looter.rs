use crate::helpers::*;
use crate::ids::DRAGONBORN_LOOTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Dragonborn Looter: {1}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONBORN_LOOTER,
        "Dragonborn Looter",
        "{1}{U}",
        &["Dragon", "Rogue"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], loot())
            .with_text("{1}, {T}: Draw a card, then discard a card."),
    )
}
