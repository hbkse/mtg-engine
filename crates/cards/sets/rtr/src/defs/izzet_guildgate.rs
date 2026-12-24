use crate::helpers::*;
use crate::ids::IZZET_GUILDGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gate(IZZET_GUILDGATE, "Izzet Guildgate", [Blue, Red])
}
