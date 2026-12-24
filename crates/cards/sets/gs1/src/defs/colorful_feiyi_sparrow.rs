use crate::ids::COLORFUL_FEIYI_SPARROW;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Colorful Feiyi Sparrow: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLORFUL_FEIYI_SPARROW,
        "Colorful Feiyi Sparrow",
        "{1}{W}",
        &["Bird"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
}
