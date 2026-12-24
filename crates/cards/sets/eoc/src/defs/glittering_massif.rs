use crate::ids::GLITTERING_MASSIF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Glittering Massif: ({T}: Add {R} or {W}.)
// This land enters tapped.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(GLITTERING_MASSIF, "Glittering Massif")
        .with_subtypes(&["Mountain", "Plains"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::cycling("{2}"))
}
