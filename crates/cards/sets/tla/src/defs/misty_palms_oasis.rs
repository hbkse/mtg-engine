use crate::helpers::*;
use crate::ids::MISTY_PALMS_OASIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Misty Palms Oasis: This land enters tapped.
// {T}: Add {W} or {B}.
// {4}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual(MISTY_PALMS_OASIS, "Misty Palms Oasis", [White, Black])
}
