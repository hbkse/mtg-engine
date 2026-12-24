use crate::helpers::*;
use crate::ids::FREEDOM_FIGHTER_RECRUIT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Freedom Fighter Recruit: Freedom Fighter Recruit's power is equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FREEDOM_FIGHTER_RECRUIT,
        "Freedom Fighter Recruit",
        "{1}{R}",
        &["Human", "Rebel", "Ally"],
        0,
        2,
    )
    .star_pt(true, false)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: Amount::Fixed(2),
        },
    ))
}
