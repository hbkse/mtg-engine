use crate::helpers::ice_age::talisman;
use crate::ids::HEMATITE_TALISMAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Hematite Talisman: Whenever a player casts a red spell, you may pay {3}. If you do, untap target permanent.
pub fn card() -> CardDefinition {
    talisman(HEMATITE_TALISMAN, "Hematite Talisman", Color::Red)
}
