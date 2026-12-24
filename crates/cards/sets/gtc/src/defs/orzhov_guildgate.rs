use crate::helpers::*;
use crate::ids::ORZHOV_GUILDGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gate(ORZHOV_GUILDGATE, "Orzhov Guildgate", [White, Black])
}
