use crate::helpers::*;
use crate::ids::DIMIR_GUILDGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gate(DIMIR_GUILDGATE, "Dimir Guildgate", [Blue, Black])
}
