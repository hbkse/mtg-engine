use crate::helpers::*;
use crate::ids::SUN_BLESSED_PEAK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Sun-Blessed Peak: This land enters tapped.
// {T}: Add {R} or {W}.
// {4}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual(SUN_BLESSED_PEAK, "Sun-Blessed Peak", [Red, White])
}
