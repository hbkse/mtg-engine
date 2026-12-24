use crate::ids::TWO_HEADED_CERBERUS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Two-Headed Cerberus: Double strike (This creature deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWO_HEADED_CERBERUS,
        "Two-Headed Cerberus",
        "{1}{R}{R}",
        &["Dog"],
        1,
        2,
    )
    .with_keywords(&[Keyword::DoubleStrike])
}
