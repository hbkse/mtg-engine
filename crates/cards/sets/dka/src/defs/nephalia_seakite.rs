use crate::ids::NEPHALIA_SEAKITE;
use mtg_engine_core::ability::Keyword::{Flash, Flying};
use mtg_engine_core::card::CardDefinition;

// Nephalia Seakite: Flash (You may cast this spell any time you could cast an instant.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEPHALIA_SEAKITE,
        "Nephalia Seakite",
        "{3}{U}",
        &["Bird"],
        2,
        3,
    )
    .with_keywords(&[Flash, Flying])
}
