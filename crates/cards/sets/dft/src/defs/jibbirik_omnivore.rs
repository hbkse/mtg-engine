use crate::ids::JIBBIRIK_OMNIVORE;
use mtg_engine_core::card::CardDefinition;

// Jibbirik Omnivore has no rules text.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JIBBIRIK_OMNIVORE,
        "Jibbirik Omnivore",
        "{1}{G}",
        &["Beast"],
        3,
        2,
    )
}
