use crate::helpers::*;
use crate::ids::SIMIC_SIGNET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Simic Signet: {1}, {T}: Add {G}{U}.
pub fn card() -> CardDefinition {
    signet(SIMIC_SIGNET, "Simic Signet", [Green, Blue])
}
