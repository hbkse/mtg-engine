use crate::helpers::*;
use crate::ids::DIMIR_SIGNET;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Dimir Signet: {1}, {T}: Add {U}{B}.
pub fn card() -> CardDefinition {
    signet(
        DIMIR_SIGNET,
        "Dimir Signet",
        [ManaType::Blue, ManaType::Black],
    )
}
