use crate::ids::PEARLED_UNICORN;
use mtg_engine_core::card::CardDefinition;

// Pearled Unicorn: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEARLED_UNICORN,
        "Pearled Unicorn",
        "{2}{W}",
        &["Unicorn"],
        2,
        2,
    )
}
