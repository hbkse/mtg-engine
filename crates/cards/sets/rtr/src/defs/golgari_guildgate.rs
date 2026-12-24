use crate::helpers::*;
use crate::ids::GOLGARI_GUILDGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gate(GOLGARI_GUILDGATE, "Golgari Guildgate", [Black, Green])
}
