use crate::ids::NORWOOD_RANGER;
use mtg_engine_core::card::CardDefinition;

// Norwood Ranger: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORWOOD_RANGER,
        "Norwood Ranger",
        "{G}",
        &["Elf", "Scout", "Ranger"],
        1,
        2,
    )
}
