use crate::ids::SILVER_ERNE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Silver Erne: Flying, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVER_ERNE, "Silver Erne", "{3}{U}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
}
