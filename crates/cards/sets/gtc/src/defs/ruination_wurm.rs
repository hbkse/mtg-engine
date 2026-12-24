use crate::ids::RUINATION_WURM;
use mtg_engine_core::card::*;

// Ruination Wurm:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUINATION_WURM,
        "Ruination Wurm",
        "{4}{R}{G}",
        &["Wurm"],
        7,
        6,
    )
}
