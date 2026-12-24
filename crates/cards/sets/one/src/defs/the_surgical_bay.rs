use crate::helpers::*;
use crate::ids::THE_SURGICAL_BAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Blue;

// The Surgical Bay: This land enters tapped.
// {T}: Add {U}.
// {1}{U}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sphere_land(THE_SURGICAL_BAY, "The Surgical Bay", Blue)
}
