use crate::helpers::*;
use crate::ids::BLEACHBONE_VERGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, White};

// Bleachbone Verge: {T}: Add {B}.
// {T}: Add {W}. Activate only if you control a Plains or a Swamp.
pub fn card() -> CardDefinition {
    verge(
        BLEACHBONE_VERGE,
        "Bleachbone Verge",
        Black,
        White,
        ["Plains", "Swamp"],
    )
}
