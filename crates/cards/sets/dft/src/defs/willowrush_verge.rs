use crate::helpers::*;
use crate::ids::WILLOWRUSH_VERGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Green};

// Willowrush Verge: {T}: Add {U}.
// {T}: Add {G}. Activate only if you control a Forest or an Island.
pub fn card() -> CardDefinition {
    verge(
        WILLOWRUSH_VERGE,
        "Willowrush Verge",
        Blue,
        Green,
        ["Forest", "Island"],
    )
}
