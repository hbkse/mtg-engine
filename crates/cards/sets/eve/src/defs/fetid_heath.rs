use crate::helpers::*;
use crate::ids::FETID_HEATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Fetid Heath: {T}: Add {C}.
// {W/B}, {T}: Add {W}{W}, {W}{B}, or {B}{B}.
pub fn card() -> CardDefinition {
    filter_land(
        FETID_HEATH,
        "Fetid Heath",
        "{W/B}",
        [ManaType::White, ManaType::Black],
    )
}
