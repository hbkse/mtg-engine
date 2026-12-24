use crate::helpers::*;
use crate::ids::ALLOY_MYR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Alloy Myr: {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALLOY_MYR, "Alloy Myr", "{3}", &["Myr"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
