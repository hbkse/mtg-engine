use crate::ids::JHESSIAN_LOOKOUT;
use mtg_engine_core::card::CardDefinition;

// Jhessian Lookout:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHESSIAN_LOOKOUT,
        "Jhessian Lookout",
        "{1}{U}",
        &["Human", "Scout"],
        2,
        1,
    )
}
