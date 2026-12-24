use crate::ids::ZAGOTH_CRYSTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Zagoth Crystal: {T}: Add {B}, {G}, or {U}.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ZAGOTH_CRYSTAL, "Zagoth Crystal", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Black,
            ManaType::Green,
            ManaType::Blue,
        ]))
        .with_ability(Ability::cycling("{2}"))
}
