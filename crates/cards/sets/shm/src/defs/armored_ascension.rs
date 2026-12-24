use crate::helpers::*;
use crate::ids::ARMORED_ASCENSION;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Armored Ascension: Enchant creature
// Enchanted creature gets +1/+1 for each Plains you control and has flying.
pub fn card() -> CardDefinition {
    let plains = || count(ObjectFilter::permanent().subtype("Plains").you_control());
    CardDefinition::aura(
        ARMORED_ASCENSION,
        "Armored Ascension",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: plains(),
        toughness: plains(),
    }))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
