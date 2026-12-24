use crate::helpers::*;
use crate::ids::TEMPLE_OF_TRIUMPH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    temple(TEMPLE_OF_TRIUMPH, "Temple of Triumph", [Red, White])
}
