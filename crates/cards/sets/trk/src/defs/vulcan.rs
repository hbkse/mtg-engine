use crate::helpers::*;
use crate::ids::VULCAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, White};

// Vulcan: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    trk_planet(VULCAN, "Vulcan", [White, Blue])
}
