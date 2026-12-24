use crate::helpers::*;
use crate::ids::VIVID_GROVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Vivid Grove: This land enters tapped with two charge counters on it.
// {T}: Add {G}.
// {T}, Remove a charge counter from this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    vivid_land(VIVID_GROVE, "Vivid Grove", ManaType::Green)
}
