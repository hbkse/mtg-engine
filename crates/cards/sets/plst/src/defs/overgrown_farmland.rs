use crate::helpers::*;
use crate::ids::OVERGROWN_FARMLAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Overgrown Farmland: This land enters tapped unless you control two or more other lands. {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    slow_land(OVERGROWN_FARMLAND, "Overgrown Farmland", [Green, White])
}
