use crate::ids::SPECTRAL_RIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Spectral Rider: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_RIDER,
        "Spectral Rider",
        "{W}{W}",
        &["Spirit", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Intimidate])
}
