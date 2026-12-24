use crate::ids::CANYON_SLOUGH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Canyon Slough: ({T}: Add {B} or {R}.)
// This land enters tapped.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(CANYON_SLOUGH, "Canyon Slough")
        .with_subtypes(&["Swamp", "Mountain"])
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Black,
            ManaType::Red,
        ]))
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::cycling("{2}"))
}
