use crate::helpers::*;
use crate::ids::JETMIRS_GARDEN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Jetmir's Garden: ({T}: Add {R}, {G}, or {W}.)
// This land enters tapped.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    tri_land(
        JETMIRS_GARDEN,
        "Jetmir's Garden",
        ["Mountain", "Forest", "Plains"],
        [Red, Green, White],
    )
}
