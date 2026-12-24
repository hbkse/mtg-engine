use crate::helpers::*;
use crate::ids::THORNSPIRE_VERGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Green, Red};

// Thornspire Verge: {T}: Add {R}.
// {T}: Add {G}. Activate only if you control a Mountain or a Forest.
pub fn card() -> CardDefinition {
    verge(
        THORNSPIRE_VERGE,
        "Thornspire Verge",
        Red,
        Green,
        ["Mountain", "Forest"],
    )
}
