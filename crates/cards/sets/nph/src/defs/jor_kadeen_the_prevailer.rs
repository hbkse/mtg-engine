use crate::helpers::*;
use crate::ids::JOR_KADEEN_THE_PREVAILER;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Jor Kadeen, the Prevailer: First strike
// Metalcraft — Creatures you control get +3/+0 as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOR_KADEEN_THE_PREVAILER,
        "Jor Kadeen, the Prevailer",
        "{3}{R}{W}",
        &["Human", "Warrior"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
}
