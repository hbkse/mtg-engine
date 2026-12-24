use crate::helpers::*;
use crate::ids::EARTH_SERVANT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Earth Servant: This creature gets +0/+1 for each Mountain you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTH_SERVANT,
        "Earth Servant",
        "{5}{R}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Fixed(0),
        toughness: count(ObjectFilter::permanent().subtype("Mountain").you_control()),
    }))
}
