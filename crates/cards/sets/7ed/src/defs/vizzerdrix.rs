use crate::ids::VIZZERDRIX;
use mtg_engine_core::card::CardDefinition;

// Vizzerdrix: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIZZERDRIX,
        "Vizzerdrix",
        "{6}{U}",
        &["Rabbit", "Beast"],
        6,
        6,
    )
}
