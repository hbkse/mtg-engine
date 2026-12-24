use crate::helpers::*;
use crate::ids::MAZE_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Maze Sentinel: Vigilance
// Multicolored creatures you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAZE_SENTINEL,
        "Maze Sentinel",
        "{5}{W}",
        &["Elemental"],
        3,
        6,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::grant(
        creatures_you_control().multicolored(),
        Keyword::Vigilance,
    ))
}
