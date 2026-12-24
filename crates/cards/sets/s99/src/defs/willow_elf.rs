use crate::ids::WILLOW_ELF;
use mtg_engine_core::card::CardDefinition;

// Willow Elf: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILLOW_ELF, "Willow Elf", "{G}", &["Elf"], 1, 1)
}
