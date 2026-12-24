use crate::helpers::*;
use crate::ids::VIVID_MARSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Vivid Marsh: This land enters tapped with two charge counters on it.
// {T}: Add {B}.
// {T}, Remove a charge counter from this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    vivid_land(VIVID_MARSH, "Vivid Marsh", ManaType::Black)
}
