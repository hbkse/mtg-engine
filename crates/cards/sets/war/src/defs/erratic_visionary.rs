use crate::helpers::*;
use crate::ids::ERRATIC_VISIONARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Erratic Visionary: {1}{U}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERRATIC_VISIONARY,
        "Erratic Visionary",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{U}"), Cost::Tap], vec![], loot())
            .with_text("{1}{U}, {T}: Draw a card, then discard a card."),
    )
}
