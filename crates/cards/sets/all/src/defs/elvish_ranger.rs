use crate::ids::ELVISH_RANGER;
use mtg_engine_core::card::CardDefinition;

// Elvish Ranger: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_RANGER,
        "Elvish Ranger",
        "{2}{G}",
        &["Elf", "Ranger"],
        4,
        1,
    )
}
