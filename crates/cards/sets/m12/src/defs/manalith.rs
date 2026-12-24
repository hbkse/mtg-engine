use crate::helpers::*;
use crate::ids::MANALITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Manalith: {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MANALITH, "Manalith", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
