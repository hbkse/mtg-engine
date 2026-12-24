use crate::helpers::*;
use crate::ids::BLACK_WARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Black Ward: Enchant creature
// Enchanted creature has protection from black. This effect doesn't remove this Aura.
pub fn card() -> CardDefinition {
    color_ward(BLACK_WARD, "Black Ward", Color::Black)
}
