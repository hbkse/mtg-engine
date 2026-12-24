use crate::ids::TIGEREYE_CAMEO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Tigereye Cameo: {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TIGEREYE_CAMEO, "Tigereye Cameo", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, White]))
}
