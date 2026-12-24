use crate::helpers::*;
use crate::ids::MAZE_RUSHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Maze Rusher: Haste (This creature can attack and {T} as soon as it comes under your control.)
// Multicolored creatures you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAZE_RUSHER, "Maze Rusher", "{5}{R}", &["Elemental"], 6, 3)
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::grant(
            creatures_you_control().multicolored(),
            Keyword::Haste,
        ))
}
