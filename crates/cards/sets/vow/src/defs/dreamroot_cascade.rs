use crate::helpers::*;
use crate::ids::DREAMROOT_CASCADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Dreamroot Cascade: This land enters tapped unless you control two or more other lands.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    slow_land(DREAMROOT_CASCADE, "Dreamroot Cascade", [Green, Blue])
}
