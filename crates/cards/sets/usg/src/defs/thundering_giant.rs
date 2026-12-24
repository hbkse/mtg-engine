use crate::ids::THUNDERING_GIANT;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;

// Thundering Giant: Haste (This creature can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERING_GIANT,
        "Thundering Giant",
        "{3}{R}{R}",
        &["Giant"],
        4,
        3,
    )
    .with_keywords(&[Haste])
}
