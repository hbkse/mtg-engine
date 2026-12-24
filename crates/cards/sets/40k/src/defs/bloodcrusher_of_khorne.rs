use crate::helpers::*;
use crate::ids::BLOODCRUSHER_OF_KHORNE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Bloodcrusher of Khorne: Trample
// Devastating Charge — Other creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODCRUSHER_OF_KHORNE,
        "Bloodcrusher of Khorne",
        "{3}{R}",
        &["Demon", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::grant(
        creatures_you_control().other(),
        Keyword::Trample,
    ))
}
