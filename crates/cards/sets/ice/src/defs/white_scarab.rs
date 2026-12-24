use crate::helpers::ice_age::scarab;
use crate::ids::WHITE_SCARAB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// White Scarab: Enchant creature
// Enchanted creature can't be blocked by white creatures.
// Enchanted creature gets +2/+2 as long as an opponent controls a white permanent.
pub fn card() -> CardDefinition {
    scarab(WHITE_SCARAB, "White Scarab", Color::White)
}
