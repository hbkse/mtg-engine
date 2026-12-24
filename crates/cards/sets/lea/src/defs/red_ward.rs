use crate::helpers::*;
use crate::ids::RED_WARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Red Ward: Enchant creature
// Enchanted creature has protection from red. This effect doesn't remove this Aura.
pub fn card() -> CardDefinition {
    color_ward(RED_WARD, "Red Ward", Color::Red)
}
