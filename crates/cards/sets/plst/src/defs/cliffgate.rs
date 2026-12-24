use crate::helpers::*;
use crate::ids::CLIFFGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Cliffgate: This land enters tapped.
// As this land enters, choose a color other than red.
// {T}: Add {R} or one mana of the chosen color.
pub fn card() -> CardDefinition {
    chosen_color_gate(CLIFFGATE, "Cliffgate", ManaType::Red)
}
