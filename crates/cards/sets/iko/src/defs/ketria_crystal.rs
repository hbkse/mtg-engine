use crate::ids::KETRIA_CRYSTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Ketria Crystal: {T}: Add {G}, {U}, or {R}.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KETRIA_CRYSTAL, "Ketria Crystal", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Green,
            ManaType::Blue,
            ManaType::Red,
        ]))
        .with_ability(Ability::cycling("{2}"))
}
