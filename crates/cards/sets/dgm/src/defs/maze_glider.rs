use crate::helpers::*;
use crate::ids::MAZE_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Maze Glider: Flying
// Multicolored creatures you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAZE_GLIDER, "Maze Glider", "{5}{U}", &["Elemental"], 3, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::grant(
            creatures_you_control().multicolored(),
            Keyword::Flying,
        ))
}
