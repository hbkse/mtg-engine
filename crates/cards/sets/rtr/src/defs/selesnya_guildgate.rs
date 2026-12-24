use crate::helpers::*;
use crate::ids::SELESNYA_GUILDGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gate(SELESNYA_GUILDGATE, "Selesnya Guildgate", [Green, White])
}
