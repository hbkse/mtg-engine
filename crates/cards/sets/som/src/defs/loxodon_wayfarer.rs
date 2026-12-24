use crate::ids::LOXODON_WAYFARER;
use mtg_engine_core::card::CardDefinition;

// Loxodon Wayfarer:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_WAYFARER,
        "Loxodon Wayfarer",
        "{2}{W}",
        &["Elephant", "Monk"],
        1,
        5,
    )
}
