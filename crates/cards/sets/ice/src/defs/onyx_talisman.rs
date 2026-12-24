use crate::helpers::ice_age::talisman;
use crate::ids::ONYX_TALISMAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Onyx Talisman: Whenever a player casts a black spell, you may pay {3}. If you do, untap target permanent.
pub fn card() -> CardDefinition {
    talisman(ONYX_TALISMAN, "Onyx Talisman", Color::Black)
}
