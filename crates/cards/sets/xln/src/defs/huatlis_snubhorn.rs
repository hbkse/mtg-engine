use crate::ids::HUATLIS_SNUBHORN;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;

// Huatli's Snubhorn: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUATLIS_SNUBHORN,
        "Huatli's Snubhorn",
        "{1}{W}",
        &["Dinosaur"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
}
