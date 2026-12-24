use crate::ids::KNIGHT_OF_THE_TUSK;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Knight of the Tusk: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_THE_TUSK,
        "Knight of the Tusk",
        "{4}{W}{W}",
        &["Human", "Knight"],
        3,
        7,
    )
    .with_keywords(&[Vigilance])
}
