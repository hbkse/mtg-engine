use crate::ids::LOWLAND_GIANT;
use mtg_engine_core::card::CardDefinition;

// Lowland Giant:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOWLAND_GIANT,
        "Lowland Giant",
        "{2}{R}{R}",
        &["Giant"],
        4,
        3,
    )
}
