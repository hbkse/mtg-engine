use crate::helpers::*;
use crate::ids::MANOR_GATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Manor Gate: This land enters tapped.
// As this land enters, choose a color other than green.
// {T}: Add {G} or one mana of the chosen color.
pub fn card() -> CardDefinition {
    chosen_color_gate(MANOR_GATE, "Manor Gate", ManaType::Green)
}
