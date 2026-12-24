use crate::ids::SUNDIAL_DAWN_TYRANT;
use mtg_engine_core::card::{CardDefinition, CardType};

// Sundial, Dawn Tyrant: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNDIAL_DAWN_TYRANT,
        "Sundial, Dawn Tyrant",
        "{1}{W}",
        &["Construct"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
}
