use crate::helpers::*;
use crate::ids::UTOPIA_TREE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Utopia Tree: {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UTOPIA_TREE, "Utopia Tree", "{1}{G}", &["Plant"], 0, 2)
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
