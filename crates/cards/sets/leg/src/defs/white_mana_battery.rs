use crate::helpers::*;
use crate::ids::WHITE_MANA_BATTERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// White Mana Battery: {2}, {T}: Put a charge counter on this artifact. {T},
// Remove any number of charge counters from this artifact: Add {W}, then add
// an additional {W} for each charge counter removed this way.
pub fn card() -> CardDefinition {
    mana_battery(WHITE_MANA_BATTERY, "White Mana Battery", ManaType::White)
}
