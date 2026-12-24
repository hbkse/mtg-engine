use crate::helpers::*;
use crate::ids::AGGRESSIVE_MAMMOTH;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Aggressive Mammoth: Trample. Other creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGGRESSIVE_MAMMOTH,
        "Aggressive Mammoth",
        "{3}{G}{G}{G}",
        &["Elephant"],
        8,
        8,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::grant(creatures_you_control().other(), Trample))
}
