use crate::helpers::*;
use crate::ids::BLUE_WARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Blue Ward: Enchant creature
// Enchanted creature has protection from blue. This effect doesn't remove this Aura.
pub fn card() -> CardDefinition {
    color_ward(BLUE_WARD, "Blue Ward", Color::Blue)
}
