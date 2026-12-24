use crate::ids::NAGA_ETERNAL;
use mtg_engine_core::card::CardDefinition;

// Naga Eternal:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAGA_ETERNAL,
        "Naga Eternal",
        "{2}{U}",
        &["Zombie", "Snake"],
        3,
        2,
    )
}
