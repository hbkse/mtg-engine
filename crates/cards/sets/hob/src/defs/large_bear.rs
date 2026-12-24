use crate::ids::LARGE_BEAR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Large Bear: Reach, trample, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(LARGE_BEAR, "Large Bear", "{3}{B/G}{B/G}", &["Bear"], 5, 5)
        .with_keywords(&[Reach, Trample, Haste])
}
