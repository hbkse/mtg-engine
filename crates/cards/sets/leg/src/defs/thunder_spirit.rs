use crate::ids::THUNDER_SPIRIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Thunder Spirit: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDER_SPIRIT,
        "Thunder Spirit",
        "{1}{W}{W}",
        &["Elemental", "Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
}
