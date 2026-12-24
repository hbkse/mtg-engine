use crate::ids::FERAL_ABOMINATION;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;

// Feral Abomination: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERAL_ABOMINATION,
        "Feral Abomination",
        "{5}{B}",
        &["Thrull"],
        5,
        5,
    )
    .with_keywords(&[Deathtouch])
}
