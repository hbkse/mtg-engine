use crate::helpers::*;
use crate::ids::WOODLAND_WANDERER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Woodland Wanderer: Vigilance, trample
// Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLAND_WANDERER,
        "Woodland Wanderer",
        "{3}{G}",
        &["Elemental"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(converge_counters())
}
