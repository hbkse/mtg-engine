use crate::ids::PLOVER_KNIGHTS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Plover Knights: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLOVER_KNIGHTS,
        "Plover Knights",
        "{3}{W}{W}",
        &["Kithkin", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
}
