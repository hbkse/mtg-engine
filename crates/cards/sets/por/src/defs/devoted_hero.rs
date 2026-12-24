use crate::ids::DEVOTED_HERO;
use mtg_engine_core::card::CardDefinition;

// Devoted Hero: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOTED_HERO,
        "Devoted Hero",
        "{W}",
        &["Elf", "Soldier"],
        1,
        2,
    )
}
