use crate::helpers::*;
use crate::ids::BLACK_MANA_BATTERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Black Mana Battery: {2}, {T}: Put a charge counter on this artifact. {T},
// Remove any number of charge counters from this artifact: Add {B}, then add
// an additional {B} for each charge counter removed this way.
pub fn card() -> CardDefinition {
    mana_battery(BLACK_MANA_BATTERY, "Black Mana Battery", ManaType::Black)
}
