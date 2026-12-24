use crate::ids::DAWNS_LIGHT_ARCHER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Dawn's Light Archer: Flash
// Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNS_LIGHT_ARCHER,
        "Dawn's Light Archer",
        "{2}{G}",
        &["Elf", "Archer"],
        4,
        2,
    )
    .with_keywords(&[Flash, Reach])
}
