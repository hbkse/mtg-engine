use crate::helpers::ice_age::scarab;
use crate::ids::BLACK_SCARAB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Black Scarab: Enchant creature
// Enchanted creature can't be blocked by black creatures.
// Enchanted creature gets +2/+2 as long as an opponent controls a black permanent.
pub fn card() -> CardDefinition {
    scarab(BLACK_SCARAB, "Black Scarab", Color::Black)
}
