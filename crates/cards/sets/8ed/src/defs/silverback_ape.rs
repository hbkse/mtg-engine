use crate::ids::SILVERBACK_APE;
use mtg_engine_core::card::CardDefinition;

// Silverback Ape: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERBACK_APE,
        "Silverback Ape",
        "{3}{G}{G}",
        &["Ape"],
        5,
        5,
    )
}
