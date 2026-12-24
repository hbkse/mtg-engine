use crate::helpers::*;
use crate::ids::THE_HUNTER_MAZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Green;

// The Hunter Maze: This land enters tapped.
// {T}: Add {G}.
// {1}{G}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sphere_land(THE_HUNTER_MAZE, "The Hunter Maze", Green)
}
