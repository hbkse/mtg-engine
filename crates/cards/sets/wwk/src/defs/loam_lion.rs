use crate::helpers::*;
use crate::ids::LOAM_LION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Loam Lion: This creature gets +1/+2 as long as you control a Forest.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOAM_LION, "Loam Lion", "{W}", &["Cat"], 1, 1).with_ability(
        Ability::as_long_as(
            control_at_least(ObjectFilter::permanent().subtype("Forest"), 1),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(2),
            },
        ),
    )
}
