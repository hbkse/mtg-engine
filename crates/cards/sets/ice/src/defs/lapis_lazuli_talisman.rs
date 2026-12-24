use crate::helpers::ice_age::talisman;
use crate::ids::LAPIS_LAZULI_TALISMAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Lapis Lazuli Talisman: Whenever a player casts a blue spell, you may pay {3}. If you do, untap target permanent.
pub fn card() -> CardDefinition {
    talisman(LAPIS_LAZULI_TALISMAN, "Lapis Lazuli Talisman", Color::Blue)
}
