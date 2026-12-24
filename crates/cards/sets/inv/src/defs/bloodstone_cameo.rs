use crate::ids::BLOODSTONE_CAMEO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Bloodstone Cameo: {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLOODSTONE_CAMEO, "Bloodstone Cameo", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Red]))
}
