use crate::ids::OBELISK_OF_NAYA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Green, Red, White};

// Obelisk of Naya: {T}: Add {R}, {G}, or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBELISK_OF_NAYA, "Obelisk of Naya", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green, White]))
}
