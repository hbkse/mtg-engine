use crate::ids::SCATTERED_GROVES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Scattered Groves: ({T}: Add {G} or {W}.)
// This land enters tapped.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SCATTERED_GROVES, "Scattered Groves")
        .with_subtypes(&["Forest", "Plains"])
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Green,
            ManaType::White,
        ]))
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::cycling("{2}"))
}
