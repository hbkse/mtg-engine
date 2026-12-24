use crate::helpers::ice_age::scarab;
use crate::ids::RED_SCARAB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Red Scarab: Enchant creature
// Enchanted creature can't be blocked by red creatures.
// Enchanted creature gets +2/+2 as long as an opponent controls a red permanent.
pub fn card() -> CardDefinition {
    scarab(RED_SCARAB, "Red Scarab", Color::Red)
}
