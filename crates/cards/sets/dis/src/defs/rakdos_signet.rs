use crate::helpers::*;
use crate::ids::RAKDOS_SIGNET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Rakdos Signet: {1}, {T}: Add {B}{R}.
pub fn card() -> CardDefinition {
    signet(RAKDOS_SIGNET, "Rakdos Signet", [Black, Red])
}
