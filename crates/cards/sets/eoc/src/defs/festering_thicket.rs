use crate::ids::FESTERING_THICKET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Festering Thicket: ({T}: Add {B} or {G}.)
// This land enters tapped.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(FESTERING_THICKET, "Festering Thicket")
        .with_subtypes(&["Swamp", "Forest"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::cycling("{2}"))
}
