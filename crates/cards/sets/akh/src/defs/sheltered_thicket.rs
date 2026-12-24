use crate::ids::SHELTERED_THICKET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Sheltered Thicket: ({T}: Add {R} or {G}.)
// This land enters tapped.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SHELTERED_THICKET, "Sheltered Thicket")
        .with_subtypes(&["Mountain", "Forest"])
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Red,
            ManaType::Green,
        ]))
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::cycling("{2}"))
}
