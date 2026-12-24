use crate::helpers::*;
use crate::ids::SIMA_YI_WEI_FIELD_MARSHAL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Sima Yi, Wei Field Marshal: Sima Yi's power is equal to the number of Swamps you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIMA_YI_WEI_FIELD_MARSHAL,
        "Sima Yi, Wei Field Marshal",
        "{5}{B}",
        &["Human", "Soldier"],
        0,
        4,
    )
    .star_pt(true, false)
    .legendary()
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::permanent().subtype("Swamp").you_control()),
            toughness: Amount::Fixed(4),
        },
    ))
}
