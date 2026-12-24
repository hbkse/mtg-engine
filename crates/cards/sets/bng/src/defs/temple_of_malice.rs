use crate::helpers::*;
use crate::ids::TEMPLE_OF_MALICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    temple(TEMPLE_OF_MALICE, "Temple of Malice", [Black, Red])
}
