use crate::helpers::*;
use crate::ids::EXPEDITION_CHAMPION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Expedition Champion: This creature gets +2/+0 as long as you control another Warrior.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPEDITION_CHAMPION,
        "Expedition Champion",
        "{2}{R}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_ability(Ability::as_long_as(
        you_control_one(ObjectFilter::permanent().subtype("Warrior").other()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
