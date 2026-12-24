use crate::ids::TASSELED_DROMEDARY;
use mtg_engine_core::card::CardDefinition;

// Tasseled Dromedary:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TASSELED_DROMEDARY,
        "Tasseled Dromedary",
        "{W}",
        &["Camel"],
        0,
        4,
    )
}
