use crate::helpers::*;
use crate::ids::SIMIC_GUILDGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gate(SIMIC_GUILDGATE, "Simic Guildgate", [Green, Blue])
}
