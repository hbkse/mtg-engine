use crate::ids::STOMPER_CUB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Stomper Cub: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(STOMPER_CUB, "Stomper Cub", "{3}{G}{G}", &["Beast"], 5, 3)
        .with_keywords(&[Keyword::Trample])
}
