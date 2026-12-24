use crate::ids::ACCURSED_SPIRIT;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Accursed Spirit: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACCURSED_SPIRIT,
        "Accursed Spirit",
        "{3}{B}",
        &["Spirit"],
        3,
        2,
    )
    .with_keywords(&[Intimidate])
}
