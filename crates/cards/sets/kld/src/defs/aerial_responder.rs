use crate::ids::AERIAL_RESPONDER;
use mtg_engine_core::ability::Keyword::{Flying, Lifelink, Vigilance};
use mtg_engine_core::card::CardDefinition;

// Aerial Responder: Flying, vigilance, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERIAL_RESPONDER,
        "Aerial Responder",
        "{1}{W}{W}",
        &["Dwarf", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Flying, Vigilance, Lifelink])
}
