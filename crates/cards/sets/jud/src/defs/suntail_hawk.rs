use crate::ids::SUNTAIL_HAWK;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Suntail Hawk: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUNTAIL_HAWK, "Suntail Hawk", "{W}", &["Bird"], 1, 1)
        .with_keywords(&[Flying])
}
