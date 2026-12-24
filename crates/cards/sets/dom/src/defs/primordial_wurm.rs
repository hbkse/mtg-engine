use crate::ids::PRIMORDIAL_WURM;
use mtg_engine_core::card::CardDefinition;

// Primordial Wurm:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMORDIAL_WURM,
        "Primordial Wurm",
        "{4}{G}{G}",
        &["Wurm"],
        7,
        6,
    )
}
