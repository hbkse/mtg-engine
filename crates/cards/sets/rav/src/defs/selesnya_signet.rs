use crate::helpers::*;
use crate::ids::SELESNYA_SIGNET;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Selesnya Signet: {1}, {T}: Add {G}{W}.
pub fn card() -> CardDefinition {
    signet(
        SELESNYA_SIGNET,
        "Selesnya Signet",
        [ManaType::Green, ManaType::White],
    )
}
