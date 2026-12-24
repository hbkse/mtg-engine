use crate::helpers::*;
use crate::ids::WARDED_BATTLEMENTS;
use mtg_engine_core::ability::{Ability, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;

// Warded Battlements: Defender (This creature can't attack.)
// Attacking creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARDED_BATTLEMENTS,
        "Warded Battlements",
        "{2}{W}",
        &["Wall"],
        0,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(Ability::anthem(creatures_you_control().attacking(), 1, 0))
}
