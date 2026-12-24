use crate::ids::BEAR_CUB;
use mtg_engine_core::card::CardDefinition;

// Bear Cub: vanilla 2/2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BEAR_CUB, "Bear Cub", "{1}{G}", &["Bear"], 2, 2)
}
