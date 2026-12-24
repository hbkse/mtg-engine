use crate::ids::PHANTOM_MONSTER;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Phantom Monster: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_MONSTER,
        "Phantom Monster",
        "{3}{U}",
        &["Illusion"],
        3,
        3,
    )
    .with_keywords(&[Flying])
}
