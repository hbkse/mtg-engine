use crate::helpers::*;
use crate::ids::AZORIUS_SIGNET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Azorius Signet: {1}, {T}: Add {W}{U}.
pub fn card() -> CardDefinition {
    signet(AZORIUS_SIGNET, "Azorius Signet", [White, Blue])
}
