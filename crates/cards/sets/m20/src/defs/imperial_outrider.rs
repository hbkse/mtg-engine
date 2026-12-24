use crate::ids::IMPERIAL_OUTRIDER;
use mtg_engine_core::card::CardDefinition;

// Imperial Outrider: (no abilities)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIAL_OUTRIDER,
        "Imperial Outrider",
        "{3}{W}",
        &["Human", "Knight"],
        1,
        5,
    )
}
