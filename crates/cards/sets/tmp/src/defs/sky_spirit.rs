use crate::ids::SKY_SPIRIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Sky Spirit: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKY_SPIRIT, "Sky Spirit", "{1}{W}{U}", &["Spirit"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
}
