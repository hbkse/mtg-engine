use crate::ids::SHIVAN_OASIS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Shivan Oasis: This land enters tapped.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHIVAN_OASIS, "Shivan Oasis")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
}
