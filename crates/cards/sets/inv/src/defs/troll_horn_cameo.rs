use crate::ids::TROLL_HORN_CAMEO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Troll-Horn Cameo: {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TROLL_HORN_CAMEO, "Troll-Horn Cameo", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
}
