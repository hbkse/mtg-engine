use crate::helpers::*;
use crate::ids::THE_AUTONOMOUS_FURNACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Red;

// The Autonomous Furnace: This land enters tapped.
// {T}: Add {R}.
// {1}{R}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sphere_land(THE_AUTONOMOUS_FURNACE, "The Autonomous Furnace", Red)
}
