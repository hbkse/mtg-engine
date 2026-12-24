use crate::ids::SAVAI_CRYSTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Savai Crystal: {T}: Add {R}, {W}, or {B}.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SAVAI_CRYSTAL, "Savai Crystal", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Red,
            ManaType::White,
            ManaType::Black,
        ]))
        .with_ability(Ability::cycling("{2}"))
}
