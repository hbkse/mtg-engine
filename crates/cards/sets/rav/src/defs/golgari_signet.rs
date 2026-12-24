use crate::helpers::*;
use crate::ids::GOLGARI_SIGNET;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Golgari Signet: {1}, {T}: Add {B}{G}.
pub fn card() -> CardDefinition {
    signet(
        GOLGARI_SIGNET,
        "Golgari Signet",
        [ManaType::Black, ManaType::Green],
    )
}
