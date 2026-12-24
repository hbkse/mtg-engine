use crate::helpers::*;
use crate::ids::VIVID_CREEK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Vivid Creek: This land enters tapped with two charge counters on it.
// {T}: Add {U}.
// {T}, Remove a charge counter from this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    vivid_land(VIVID_CREEK, "Vivid Creek", ManaType::Blue)
}
