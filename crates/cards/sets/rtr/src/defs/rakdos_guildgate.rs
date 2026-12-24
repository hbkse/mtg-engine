use crate::helpers::*;
use crate::ids::RAKDOS_GUILDGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gate(RAKDOS_GUILDGATE, "Rakdos Guildgate", [Black, Red])
}
