use crate::helpers::*;
use crate::ids::BLUE_MANA_BATTERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Blue Mana Battery: {2}, {T}: Put a charge counter on this artifact. {T},
// Remove any number of charge counters from this artifact: Add {U}, then add
// an additional {U} for each charge counter removed this way.
pub fn card() -> CardDefinition {
    mana_battery(BLUE_MANA_BATTERY, "Blue Mana Battery", ManaType::Blue)
}
