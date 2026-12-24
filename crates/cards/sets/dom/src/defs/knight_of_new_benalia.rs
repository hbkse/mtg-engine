use crate::ids::KNIGHT_OF_NEW_BENALIA;
use mtg_engine_core::card::CardDefinition;

// Knight of New Benalia:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_NEW_BENALIA,
        "Knight of New Benalia",
        "{1}{W}",
        &["Human", "Knight"],
        3,
        1,
    )
}
