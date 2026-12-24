use crate::ids::VOICELESS_SPIRIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Voiceless Spirit: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOICELESS_SPIRIT,
        "Voiceless Spirit",
        "{2}{W}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
}
