use crate::ids::LOXODON_CONVERT;
use mtg_engine_core::card::CardDefinition;

// Loxodon Convert:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_CONVERT,
        "Loxodon Convert",
        "{3}{W}",
        &["Phyrexian", "Elephant", "Soldier"],
        4,
        2,
    )
}
