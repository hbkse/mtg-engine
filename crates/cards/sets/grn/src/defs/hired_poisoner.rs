use crate::ids::HIRED_POISONER;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;

// Hired Poisoner: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIRED_POISONER,
        "Hired Poisoner",
        "{B}",
        &["Human", "Assassin"],
        1,
        1,
    )
    .with_keywords(&[Deathtouch])
}
