use crate::ids::RAUGRIN_CRYSTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Raugrin Crystal: {T}: Add {U}, {R}, or {W}.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RAUGRIN_CRYSTAL, "Raugrin Crystal", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Blue,
            ManaType::Red,
            ManaType::White,
        ]))
        .with_ability(Ability::cycling("{2}"))
}
