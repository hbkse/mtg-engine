use crate::ids::RAZORFIELD_THRESHER;
use mtg_engine_core::card::{CardDefinition, CardType};

// Razorfield Thresher:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORFIELD_THRESHER,
        "Razorfield Thresher",
        "{7}",
        &["Construct"],
        6,
        4,
    )
    .also_type(CardType::Artifact)
}
