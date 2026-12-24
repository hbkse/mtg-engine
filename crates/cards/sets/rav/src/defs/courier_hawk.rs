use crate::ids::COURIER_HAWK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Courier Hawk: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(COURIER_HAWK, "Courier Hawk", "{1}{W}", &["Bird"], 1, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
