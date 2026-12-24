use crate::ids::GHOSTLY_SENTINEL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Ghostly Sentinel: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOSTLY_SENTINEL,
        "Ghostly Sentinel",
        "{4}{W}",
        &["Kor", "Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
