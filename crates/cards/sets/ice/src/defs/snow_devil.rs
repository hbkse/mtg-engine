use crate::helpers::ice_age::snow_land;
use crate::helpers::*;
use crate::ids::SNOW_DEVIL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Snow Devil: Enchant creature
// Enchanted creature has flying.
// Enchanted creature has first strike as long as it's blocking and you control a snow land.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SNOW_DEVIL, "Snow Devil", "{1}{U}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(Ability::as_long_as(
            you_control_one(snow_land()),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached().is_blocking(),
                ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
            },
        ))
}
