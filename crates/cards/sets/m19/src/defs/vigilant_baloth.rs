use crate::ids::VIGILANT_BALOTH;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Vigilant Baloth: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIGILANT_BALOTH,
        "Vigilant Baloth",
        "{3}{G}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_keywords(&[Vigilance])
}
