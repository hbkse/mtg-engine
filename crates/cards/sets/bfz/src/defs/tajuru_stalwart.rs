use crate::helpers::*;
use crate::ids::TAJURU_STALWART;
use mtg_engine_core::card::CardDefinition;

// Tajuru Stalwart: Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAJURU_STALWART,
        "Tajuru Stalwart",
        "{2}{G}",
        &["Elf", "Scout", "Ally"],
        0,
        1,
    )
    .with_ability(converge_counters())
}
