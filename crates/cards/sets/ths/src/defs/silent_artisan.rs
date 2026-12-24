use crate::ids::SILENT_ARTISAN;
use mtg_engine_core::card::CardDefinition;

// Silent Artisan: vanilla 3/5.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILENT_ARTISAN,
        "Silent Artisan",
        "{3}{W}{W}",
        &["Giant"],
        3,
        5,
    )
}
