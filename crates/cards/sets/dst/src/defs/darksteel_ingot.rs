use crate::helpers::*;
use crate::ids::DARKSTEEL_INGOT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Darksteel Ingot: Indestructible (Effects that say "destroy" don't destroy this artifact.)
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DARKSTEEL_INGOT, "Darksteel Ingot", "{3}")
        .with_keywords(&[Indestructible])
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
