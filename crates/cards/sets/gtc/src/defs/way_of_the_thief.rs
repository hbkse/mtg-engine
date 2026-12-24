use crate::helpers::*;
use crate::ids::WAY_OF_THE_THIEF;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Way of the Thief: Enchant creature
// Enchanted creature gets +2/+2.
// Enchanted creature can't be blocked as long as you control a Gate.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WAY_OF_THE_THIEF,
        "Way of the Thief",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().subtype("Gate").you_control(), 1),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
