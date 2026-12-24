use crate::ids::SKYSPEAR_CAVALRY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Skyspear Cavalry: Flying
// Double strike (This creature deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSPEAR_CAVALRY,
        "Skyspear Cavalry",
        "{3}{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::DoubleStrike])
}
