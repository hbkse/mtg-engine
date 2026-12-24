use crate::helpers::*;
use crate::ids::DESERTED_BEACH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Deserted Beach: This land enters tapped unless you control two or more other lands. {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    slow_land(DESERTED_BEACH, "Deserted Beach", [White, Blue])
}
