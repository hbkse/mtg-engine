use crate::ids::HIGHLAND_LAKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Highland Lake: This land enters tapped.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(HIGHLAND_LAKE, "Highland Lake")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Red]))
}
