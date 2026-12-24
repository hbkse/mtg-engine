use crate::helpers::*;
use crate::ids::BLAZEMIRE_VERGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Red};

// Blazemire Verge: {T}: Add {B}.
// {T}: Add {R}. Activate only if you control a Swamp or a Mountain.
pub fn card() -> CardDefinition {
    verge(
        BLAZEMIRE_VERGE,
        "Blazemire Verge",
        Black,
        Red,
        ["Swamp", "Mountain"],
    )
}
