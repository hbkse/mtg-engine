use crate::helpers::*;
use crate::ids::GREEN_WARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Green Ward: Enchant creature
// Enchanted creature has protection from green. This effect doesn't remove this Aura.
pub fn card() -> CardDefinition {
    color_ward(GREEN_WARD, "Green Ward", Color::Green)
}
