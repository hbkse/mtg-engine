use crate::helpers::*;
use crate::ids::TWILIGHT_MIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Twilight Mire: {T}: Add {C}.
// {B/G}, {T}: Add {B}{B}, {B}{G}, or {G}{G}.
pub fn card() -> CardDefinition {
    filter_land(
        TWILIGHT_MIRE,
        "Twilight Mire",
        "{B/G}",
        [ManaType::Black, ManaType::Green],
    )
}
