use crate::ids::MAMMOTH_SPIDER;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;

// Mammoth Spider: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAMMOTH_SPIDER,
        "Mammoth Spider",
        "{4}{G}",
        &["Spider"],
        3,
        5,
    )
    .with_keywords(&[Reach])
}
