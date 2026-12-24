use crate::ids::DEFENSE_FORCE_AGGRESSOR;
use mtg_engine_core::card::CardDefinition;

// Defense Force Aggressor: a 2/1 with no rules text.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFENSE_FORCE_AGGRESSOR,
        "Defense Force Aggressor",
        "{R}",
        &["Klingon", "Warrior"],
        2,
        1,
    )
}
