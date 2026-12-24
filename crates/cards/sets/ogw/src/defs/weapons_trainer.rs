use crate::helpers::*;
use crate::ids::WEAPONS_TRAINER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Weapons Trainer: Other creatures you control get +1/+0 as long as you control an Equipment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEAPONS_TRAINER,
        "Weapons Trainer",
        "{R}{W}",
        &["Human", "Soldier", "Ally"],
        3,
        2,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().subtype("Equipment"), 1),
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().other(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}
