use crate::ids::INDATHA_CRYSTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Indatha Crystal: {T}: Add {W}, {B}, or {G}.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INDATHA_CRYSTAL, "Indatha Crystal", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::White,
            ManaType::Black,
            ManaType::Green,
        ]))
        .with_ability(Ability::cycling("{2}"))
}
