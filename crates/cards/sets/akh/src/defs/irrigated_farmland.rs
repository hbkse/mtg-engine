use crate::ids::IRRIGATED_FARMLAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Irrigated Farmland: ({T}: Add {W} or {U}.)
// This land enters tapped.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(IRRIGATED_FARMLAND, "Irrigated Farmland")
        .with_subtypes(&["Plains", "Island"])
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::White,
            ManaType::Blue,
        ]))
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::cycling("{2}"))
}
