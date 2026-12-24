use crate::ids::DEFIANT_ELF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Defiant Elf: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEFIANT_ELF, "Defiant Elf", "{G}", &["Elf"], 1, 1)
        .with_keywords(&[Keyword::Trample])
}
