use crate::helpers::*;
use crate::ids::HUSHWOOD_VERGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Green, White};

// Hushwood Verge: {T}: Add {G}.
// {T}: Add {W}. Activate only if you control a Forest or a Plains.
pub fn card() -> CardDefinition {
    verge(
        HUSHWOOD_VERGE,
        "Hushwood Verge",
        Green,
        White,
        ["Forest", "Plains"],
    )
}
