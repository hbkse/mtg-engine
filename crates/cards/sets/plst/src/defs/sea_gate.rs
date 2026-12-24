use crate::helpers::*;
use crate::ids::SEA_GATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Sea Gate: This land enters tapped.
// As this land enters, choose a color other than blue.
// {T}: Add {U} or one mana of the chosen color.
pub fn card() -> CardDefinition {
    chosen_color_gate(SEA_GATE, "Sea Gate", ManaType::Blue)
}
