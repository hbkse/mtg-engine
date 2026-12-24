use crate::ids::SHEPHERD_OF_THE_LOST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Shepherd of the Lost: Flying, first strike, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEPHERD_OF_THE_LOST,
        "Shepherd of the Lost",
        "{4}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike, Keyword::Vigilance])
}
