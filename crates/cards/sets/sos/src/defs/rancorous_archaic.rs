use crate::helpers::*;
use crate::ids::RANCOROUS_ARCHAIC;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Rancorous Archaic: Reach, trample
// Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RANCOROUS_ARCHAIC,
        "Rancorous Archaic",
        "{5}",
        &["Avatar"],
        2,
        2,
    )
    .with_keywords(&[Reach, Trample])
    .with_ability(converge_counters())
}
