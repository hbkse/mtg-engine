use crate::ids::BROODHUNTER_WURM;
use mtg_engine_core::card::CardDefinition;

// Broodhunter Wurm: vanilla 4/3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROODHUNTER_WURM,
        "Broodhunter Wurm",
        "{3}{G}",
        &["Wurm"],
        4,
        3,
    )
}
