use crate::helpers::*;
use crate::ids::CAPTAIN_OF_UMBAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Captain of Umbar: {1}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_OF_UMBAR,
        "Captain of Umbar",
        "{2}{U}",
        &["Human", "Pirate"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], loot())
            .with_text("{1}, {T}: Draw a card, then discard a card."),
    )
}
