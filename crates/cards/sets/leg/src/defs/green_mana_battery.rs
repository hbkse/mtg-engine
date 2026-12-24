use crate::helpers::*;
use crate::ids::GREEN_MANA_BATTERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Green Mana Battery: {2}, {T}: Put a charge counter on this artifact. {T},
// Remove any number of charge counters from this artifact: Add {G}, then add
// an additional {G} for each charge counter removed this way.
pub fn card() -> CardDefinition {
    mana_battery(GREEN_MANA_BATTERY, "Green Mana Battery", ManaType::Green)
}
