use crate::helpers::*;
use crate::ids::TEMPLE_OF_SILENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    temple(TEMPLE_OF_SILENCE, "Temple of Silence", [White, Black])
}
