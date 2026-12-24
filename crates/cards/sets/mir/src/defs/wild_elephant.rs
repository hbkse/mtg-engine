use crate::ids::WILD_ELEPHANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wild Elephant: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILD_ELEPHANT,
        "Wild Elephant",
        "{3}{G}",
        &["Elephant"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
}
