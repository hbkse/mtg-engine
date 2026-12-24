use crate::helpers::*;
use crate::ids::BOROS_SIGNET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Boros Signet: {1}, {T}: Add {R}{W}.
pub fn card() -> CardDefinition {
    signet(BOROS_SIGNET, "Boros Signet", [Red, White])
}
