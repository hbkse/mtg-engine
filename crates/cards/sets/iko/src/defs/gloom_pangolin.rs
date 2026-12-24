use crate::ids::GLOOM_PANGOLIN;
use mtg_engine_core::card::*;

// Gloom Pangolin:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOOM_PANGOLIN,
        "Gloom Pangolin",
        "{2}{B}",
        &["Nightmare", "Pangolin"],
        1,
        5,
    )
}
