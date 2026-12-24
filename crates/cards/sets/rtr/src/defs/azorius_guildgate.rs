use crate::helpers::*;
use crate::ids::AZORIUS_GUILDGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gate(AZORIUS_GUILDGATE, "Azorius Guildgate", [White, Blue])
}
