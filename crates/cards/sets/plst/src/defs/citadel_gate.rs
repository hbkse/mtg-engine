use crate::helpers::*;
use crate::ids::CITADEL_GATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Citadel Gate: This land enters tapped.
// As this land enters, choose a color other than white.
// {T}: Add {W} or one mana of the chosen color.
pub fn card() -> CardDefinition {
    chosen_color_gate(CITADEL_GATE, "Citadel Gate", ManaType::White)
}
