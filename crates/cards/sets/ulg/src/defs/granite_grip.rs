use crate::helpers::*;
use crate::ids::GRANITE_GRIP;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Granite Grip: Enchant creature
// Enchanted creature gets +1/+0 for each Mountain you control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GRANITE_GRIP,
        "Granite Grip",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: count(ObjectFilter::permanent().subtype("Mountain").you_control()),
        toughness: Amount::Fixed(0),
    }))
}
