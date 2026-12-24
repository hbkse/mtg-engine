use crate::ids::HIGHLAND_GIANT;
use mtg_engine_core::card::CardDefinition;

// Highland Giant: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGHLAND_GIANT,
        "Highland Giant",
        "{2}{R}{R}",
        &["Giant"],
        3,
        4,
    )
}
