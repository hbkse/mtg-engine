use crate::ids::SUBMERGED_BONEYARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Submerged Boneyard: This land enters tapped.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SUBMERGED_BONEYARD, "Submerged Boneyard")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black]))
}
