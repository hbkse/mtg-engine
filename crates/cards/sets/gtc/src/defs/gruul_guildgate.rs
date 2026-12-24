use crate::helpers::*;
use crate::ids::GRUUL_GUILDGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gate(GRUUL_GUILDGATE, "Gruul Guildgate", [Red, Green])
}
