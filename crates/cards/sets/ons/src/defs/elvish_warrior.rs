use crate::ids::ELVISH_WARRIOR;
use mtg_engine_core::card::CardDefinition;

// Elvish Warrior: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_WARRIOR,
        "Elvish Warrior",
        "{G}{G}",
        &["Elf", "Warrior"],
        2,
        3,
    )
}
