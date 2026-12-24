use crate::ids::WALKING_CORPSE;
use mtg_engine_core::card::CardDefinition;

// Walking Corpse: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALKING_CORPSE,
        "Walking Corpse",
        "{1}{B}",
        &["Zombie"],
        2,
        2,
    )
}
