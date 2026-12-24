use crate::helpers::*;
use crate::ids::ENTITY_TRACKER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Entity Tracker: Flash
// Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENTITY_TRACKER,
        "Entity Tracker",
        "{2}{U}",
        &["Human", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(eerie(), vec![], Effect::draw(1))
            .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, draw a card."),
    )
}
