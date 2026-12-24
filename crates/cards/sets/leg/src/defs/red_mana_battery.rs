use crate::helpers::*;
use crate::ids::RED_MANA_BATTERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Red Mana Battery: {2}, {T}: Put a charge counter on this artifact. {T},
// Remove any number of charge counters from this artifact: Add {R}, then add
// an additional {R} for each charge counter removed this way.
pub fn card() -> CardDefinition {
    mana_battery(RED_MANA_BATTERY, "Red Mana Battery", ManaType::Red)
}
