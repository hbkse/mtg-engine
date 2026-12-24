use crate::ids::WOODLAND_DRUID;
use mtg_engine_core::card::CardDefinition;

// Woodland Druid
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLAND_DRUID,
        "Woodland Druid",
        "{G}",
        &["Human", "Druid"],
        1,
        2,
    )
}
