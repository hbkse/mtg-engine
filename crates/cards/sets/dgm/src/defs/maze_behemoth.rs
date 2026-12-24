use crate::helpers::*;
use crate::ids::MAZE_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Maze Behemoth: Trample
// Multicolored creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAZE_BEHEMOTH,
        "Maze Behemoth",
        "{5}{G}",
        &["Elemental"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::grant(
        creatures_you_control().multicolored(),
        Keyword::Trample,
    ))
}
