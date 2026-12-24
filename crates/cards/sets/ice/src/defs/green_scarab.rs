use crate::helpers::ice_age::scarab;
use crate::ids::GREEN_SCARAB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Green Scarab: Enchant creature
// Enchanted creature can't be blocked by green creatures.
// Enchanted creature gets +2/+2 as long as an opponent controls a green permanent.
pub fn card() -> CardDefinition {
    scarab(GREEN_SCARAB, "Green Scarab", Color::Green)
}
