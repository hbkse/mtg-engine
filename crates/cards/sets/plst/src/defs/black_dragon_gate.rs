use crate::helpers::*;
use crate::ids::BLACK_DRAGON_GATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Black Dragon Gate: This land enters tapped.
// As this land enters, choose a color other than black.
// {T}: Add {B} or one mana of the chosen color.
pub fn card() -> CardDefinition {
    chosen_color_gate(BLACK_DRAGON_GATE, "Black Dragon Gate", ManaType::Black)
}
