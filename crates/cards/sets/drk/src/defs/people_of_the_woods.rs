use crate::helpers::*;
use crate::ids::PEOPLE_OF_THE_WOODS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// People of the Woods: People of the Woods's toughness is equal to the number of Forests you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEOPLE_OF_THE_WOODS,
        "People of the Woods",
        "{G}{G}",
        &["Human"],
        1,
        0,
    )
    .star_pt(false, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Fixed(1),
            toughness: count(ObjectFilter::permanent().subtype("Forest").you_control()),
        },
    ))
}
