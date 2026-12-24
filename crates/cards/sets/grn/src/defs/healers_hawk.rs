use crate::ids::HEALERS_HAWK;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Healer's Hawk: Flying, lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEALERS_HAWK, "Healer's Hawk", "{W}", &["Bird"], 1, 1)
        .with_keywords(&[Flying, Lifelink])
}
