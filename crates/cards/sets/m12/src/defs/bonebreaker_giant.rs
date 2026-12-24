use crate::ids::BONEBREAKER_GIANT;
use mtg_engine_core::card::CardDefinition;

// Bonebreaker Giant: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONEBREAKER_GIANT,
        "Bonebreaker Giant",
        "{4}{R}",
        &["Giant"],
        4,
        4,
    )
}
