use crate::helpers::*;
use crate::ids::VIVID_CRAG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Vivid Crag: This land enters tapped with two charge counters on it.
// {T}: Add {R}.
// {T}, Remove a charge counter from this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    vivid_land(VIVID_CRAG, "Vivid Crag", ManaType::Red)
}
