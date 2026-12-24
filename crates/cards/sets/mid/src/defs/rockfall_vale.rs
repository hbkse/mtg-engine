use crate::helpers::*;
use crate::ids::ROCKFALL_VALE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Rockfall Vale: This land enters tapped unless you control two or more other lands. {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    slow_land(ROCKFALL_VALE, "Rockfall Vale", [Red, Green])
}
