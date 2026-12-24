use crate::helpers::ice_age::talisman;
use crate::ids::MALACHITE_TALISMAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Malachite Talisman: Whenever a player casts a green spell, you may pay {3}. If you do, untap target permanent.
pub fn card() -> CardDefinition {
    talisman(MALACHITE_TALISMAN, "Malachite Talisman", Color::Green)
}
