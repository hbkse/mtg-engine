use crate::ids::FERAL_SHADOW;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Feral Shadow: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERAL_SHADOW,
        "Feral Shadow",
        "{2}{B}",
        &["Nightstalker"],
        2,
        1,
    )
    .with_keywords(&[Flying])
}
