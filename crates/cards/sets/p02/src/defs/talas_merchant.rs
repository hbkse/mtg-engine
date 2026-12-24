use crate::ids::TALAS_MERCHANT;
use mtg_engine_core::card::CardDefinition;

// Talas Merchant: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALAS_MERCHANT,
        "Talas Merchant",
        "{1}{U}",
        &["Human", "Pirate"],
        1,
        3,
    )
}
