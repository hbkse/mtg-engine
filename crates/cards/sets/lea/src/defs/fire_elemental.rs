use crate::ids::FIRE_ELEMENTAL;
use mtg_engine_core::card::CardDefinition;

// Fire Elemental: vanilla 5/4.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_ELEMENTAL,
        "Fire Elemental",
        "{3}{R}{R}",
        &["Elemental"],
        5,
        4,
    )
}
