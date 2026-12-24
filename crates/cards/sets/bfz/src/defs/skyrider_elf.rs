use crate::helpers::*;
use crate::ids::SKYRIDER_ELF;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Skyrider Elf: Flying
// Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYRIDER_ELF,
        "Skyrider Elf",
        "{X}{G}{U}",
        &["Elf", "Warrior", "Ally"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(converge_counters())
}
