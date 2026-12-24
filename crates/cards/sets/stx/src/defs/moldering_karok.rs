use crate::ids::MOLDERING_KAROK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Moldering Karok: Trample, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLDERING_KAROK,
        "Moldering Karok",
        "{2}{B}{G}",
        &["Zombie", "Crocodile"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Lifelink])
}
