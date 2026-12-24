use crate::helpers::ice_age::snow_land;
use crate::helpers::*;
use crate::ids::WOOLLY_MAMMOTHS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Woolly Mammoths: This creature has trample as long as you control a snow land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOOLLY_MAMMOTHS,
        "Woolly Mammoths",
        "{1}{G}{G}",
        &["Elephant"],
        3,
        2,
    )
    .with_ability(Ability::as_long_as(
        you_control_one(snow_land()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
