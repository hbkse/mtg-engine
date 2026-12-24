use crate::helpers::*;
use crate::ids::WHITE_WARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// White Ward: Enchant creature
// Enchanted creature has protection from white. This effect doesn't remove this Aura.
pub fn card() -> CardDefinition {
    color_ward(WHITE_WARD, "White Ward", Color::White)
}
