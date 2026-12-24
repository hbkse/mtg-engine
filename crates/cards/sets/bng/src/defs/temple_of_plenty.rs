use crate::helpers::*;
use crate::ids::TEMPLE_OF_PLENTY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    temple(TEMPLE_OF_PLENTY, "Temple of Plenty", [Green, White])
}
