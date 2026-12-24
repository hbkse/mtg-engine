use crate::ids::CYLIAN_ELF;
use mtg_engine_core::card::CardDefinition;

// Cylian Elf:
pub fn card() -> CardDefinition {
    CardDefinition::creature(CYLIAN_ELF, "Cylian Elf", "{1}{G}", &["Elf", "Scout"], 2, 2)
}
