use crate::helpers::ice_age::talisman;
use crate::ids::NACRE_TALISMAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Nacre Talisman: Whenever a player casts a white spell, you may pay {3}. If you do, untap target permanent.
pub fn card() -> CardDefinition {
    talisman(NACRE_TALISMAN, "Nacre Talisman", Color::White)
}
