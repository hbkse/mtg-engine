use crate::ids::WIND_SPIRIT;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Wind Spirit: Flying
// Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIND_SPIRIT,
        "Wind Spirit",
        "{4}{U}",
        &["Elemental", "Spirit"],
        3,
        2,
    )
    .with_keywords(&[Flying, Menace])
}
