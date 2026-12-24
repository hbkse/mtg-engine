use crate::helpers::*;
use crate::ids::SHATTERED_SANCTUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Shattered Sanctum: This land enters tapped unless you control two or more other lands.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    slow_land(SHATTERED_SANCTUM, "Shattered Sanctum", [White, Black])
}
