use crate::ids::OBELISK_OF_BANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Green, White};

// Obelisk of Bant: {T}: Add {G}, {W}, or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBELISK_OF_BANT, "Obelisk of Bant", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, White, Blue]))
}
