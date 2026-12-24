use crate::ids::MARHAULT_ELSDRAGON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Marhault Elsdragon: Rampage 1
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARHAULT_ELSDRAGON,
        "Marhault Elsdragon",
        "{3}{R}{R}{G}",
        &["Elf", "Warrior"],
        4,
        6,
    )
    .legendary()
    .with_ability(Ability::rampage(1))
}
