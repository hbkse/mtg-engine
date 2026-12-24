use crate::ids::ANGEL_OF_RETRIBUTION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Angel of Retribution: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_RETRIBUTION,
        "Angel of Retribution",
        "{6}{W}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
}
