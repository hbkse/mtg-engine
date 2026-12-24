use crate::ids::RUMBLING_BALOTH;
use mtg_engine_core::card::CardDefinition;

// Rumbling Baloth: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUMBLING_BALOTH,
        "Rumbling Baloth",
        "{2}{G}{G}",
        &["Beast"],
        4,
        4,
    )
}
