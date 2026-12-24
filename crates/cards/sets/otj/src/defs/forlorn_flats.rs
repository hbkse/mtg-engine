use crate::helpers::*;
use crate::ids::FORLORN_FLATS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Forlorn Flats: This land enters tapped.
// When this land enters, it deals 1 damage to target opponent.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    desert_tapland(FORLORN_FLATS, "Forlorn Flats", [White, Black])
}
