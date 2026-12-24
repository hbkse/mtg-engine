use crate::ids::ALLEY_STRANGLER;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;

// Alley Strangler: Menace
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALLEY_STRANGLER,
        "Alley Strangler",
        "{2}{B}",
        &["Aetherborn", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Menace])
}
