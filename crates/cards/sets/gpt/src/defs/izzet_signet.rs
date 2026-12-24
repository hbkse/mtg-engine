use crate::helpers::*;
use crate::ids::IZZET_SIGNET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Izzet Signet: {1}, {T}: Add {U}{R}.
pub fn card() -> CardDefinition {
    signet(IZZET_SIGNET, "Izzet Signet", [Blue, Red])
}
