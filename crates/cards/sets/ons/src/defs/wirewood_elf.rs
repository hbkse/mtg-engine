use crate::ids::WIREWOOD_ELF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Wirewood Elf: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIREWOOD_ELF,
        "Wirewood Elf",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        2,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
