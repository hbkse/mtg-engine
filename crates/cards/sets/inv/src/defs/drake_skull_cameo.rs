use crate::ids::DRAKE_SKULL_CAMEO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Drake-Skull Cameo: {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAKE_SKULL_CAMEO, "Drake-Skull Cameo", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black]))
}
