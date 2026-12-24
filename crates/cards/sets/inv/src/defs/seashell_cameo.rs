use crate::ids::SEASHELL_CAMEO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Seashell Cameo: {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SEASHELL_CAMEO, "Seashell Cameo", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue]))
}
