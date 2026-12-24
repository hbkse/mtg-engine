use crate::helpers::*;
use crate::ids::CARDASSIA_PRIME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, White};

// Cardassia Prime: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    trk_planet(CARDASSIA_PRIME, "Cardassia Prime", [White, Black])
}
