use crate::helpers::*;
use crate::ids::THE_DROSS_PITS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Black;

// The Dross Pits: This land enters tapped.
// {T}: Add {B}.
// {1}{B}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sphere_land(THE_DROSS_PITS, "The Dross Pits", Black)
}
