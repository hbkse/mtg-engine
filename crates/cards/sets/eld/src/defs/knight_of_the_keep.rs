use crate::ids::KNIGHT_OF_THE_KEEP;
use mtg_engine_core::card::CardDefinition;

// Knight of the Keep:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_THE_KEEP,
        "Knight of the Keep",
        "{2}{W}",
        &["Human", "Knight"],
        3,
        2,
    )
}
