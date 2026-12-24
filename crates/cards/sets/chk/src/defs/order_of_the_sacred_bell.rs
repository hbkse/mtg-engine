use crate::ids::ORDER_OF_THE_SACRED_BELL;
use mtg_engine_core::card::CardDefinition;

// Order of the Sacred Bell: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDER_OF_THE_SACRED_BELL,
        "Order of the Sacred Bell",
        "{3}{G}",
        &["Human", "Monk"],
        4,
        3,
    )
}
