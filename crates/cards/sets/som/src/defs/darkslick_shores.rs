use crate::helpers::*;
use crate::ids::DARKSLICK_SHORES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Darkslick Shores: This land enters tapped unless you control two or fewer other lands.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    fastland(DARKSLICK_SHORES, "Darkslick Shores", [Blue, Black])
}
