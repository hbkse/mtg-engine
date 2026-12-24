use crate::helpers::*;
use crate::ids::GLOOMLAKE_VERGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Blue};

// Gloomlake Verge: {T}: Add {U}.
// {T}: Add {B}. Activate only if you control an Island or a Swamp.
pub fn card() -> CardDefinition {
    verge(
        GLOOMLAKE_VERGE,
        "Gloomlake Verge",
        Blue,
        Black,
        ["Island", "Swamp"],
    )
}
