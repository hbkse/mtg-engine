use crate::helpers::ice_age::scarab;
use crate::ids::BLUE_SCARAB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Blue Scarab: Enchant creature
// Enchanted creature can't be blocked by blue creatures.
// Enchanted creature gets +2/+2 as long as an opponent controls a blue permanent.
pub fn card() -> CardDefinition {
    scarab(BLUE_SCARAB, "Blue Scarab", Color::Blue)
}
