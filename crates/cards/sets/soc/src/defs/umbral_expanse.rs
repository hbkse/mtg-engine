use crate::ids::UMBRAL_EXPANSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Umbral Expanse: ({T}: Add {W} or {B}.)
// This land enters tapped.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(UMBRAL_EXPANSE, "Umbral Expanse")
        .with_subtypes(&["Plains", "Swamp"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::cycling("{2}"))
}
