use crate::ids::KNIGHT_ERRANT;
use mtg_engine_core::card::CardDefinition;

// Knight Errant: (no abilities)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_ERRANT,
        "Knight Errant",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
}
