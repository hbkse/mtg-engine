use crate::helpers::*;
use crate::ids::GRUUL_SIGNET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Gruul Signet: {1}, {T}: Add {R}{G}.
pub fn card() -> CardDefinition {
    signet(GRUUL_SIGNET, "Gruul Signet", [Red, Green])
}
