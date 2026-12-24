use crate::helpers::*;
use crate::ids::MAZE_ABOMINATION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Maze Abomination: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Multicolored creatures you control have deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAZE_ABOMINATION,
        "Maze Abomination",
        "{5}{B}",
        &["Elemental"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::grant(
        creatures_you_control().multicolored(),
        Keyword::Deathtouch,
    ))
}
