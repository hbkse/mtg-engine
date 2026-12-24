use crate::ids::GRIZZLED_LEOTAU;
use mtg_engine_core::card::*;

// Grizzled Leotau:
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIZZLED_LEOTAU, "Grizzled Leotau", "{G}{W}", &["Cat"], 1, 5)
}
