use crate::helpers::*;
use crate::ids::WASTEWOOD_VERGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Green};

// Wastewood Verge: {T}: Add {G}.
// {T}: Add {B}. Activate only if you control a Swamp or a Forest.
pub fn card() -> CardDefinition {
    verge(
        WASTEWOOD_VERGE,
        "Wastewood Verge",
        Green,
        Black,
        ["Swamp", "Forest"],
    )
}
