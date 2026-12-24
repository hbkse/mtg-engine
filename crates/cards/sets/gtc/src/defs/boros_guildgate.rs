use crate::helpers::*;
use crate::ids::BOROS_GUILDGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gate(BOROS_GUILDGATE, "Boros Guildgate", [Red, White])
}
