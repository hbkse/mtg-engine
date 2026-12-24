use crate::helpers::*;
use crate::ids::DAKMOR_SORCERESS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Dakmor Sorceress: Dakmor Sorceress's power is equal to the number of Swamps you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAKMOR_SORCERESS,
        "Dakmor Sorceress",
        "{5}{B}",
        &["Human", "Wizard", "Sorcerer"],
        0,
        4,
    )
    .star_pt(true, false)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::permanent().subtype("Swamp").you_control()),
            toughness: Amount::Fixed(4),
        },
    ))
}
