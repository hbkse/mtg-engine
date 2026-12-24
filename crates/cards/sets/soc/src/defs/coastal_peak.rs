use crate::ids::COASTAL_PEAK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Coastal Peak: ({T}: Add {U} or {R}.)
// This land enters tapped.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(COASTAL_PEAK, "Coastal Peak")
        .with_subtypes(&["Island", "Mountain"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::cycling("{2}"))
}
