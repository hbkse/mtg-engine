use crate::ids::CARRION_SCREECHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Carrion Screecher: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARRION_SCREECHER,
        "Carrion Screecher",
        "{3}{B}",
        &["Zombie", "Bird"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
}
