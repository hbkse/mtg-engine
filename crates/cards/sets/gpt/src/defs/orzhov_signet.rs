use crate::helpers::*;
use crate::ids::ORZHOV_SIGNET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Orzhov Signet: {1}, {T}: Add {W}{B}.
pub fn card() -> CardDefinition {
    signet(ORZHOV_SIGNET, "Orzhov Signet", [White, Black])
}
