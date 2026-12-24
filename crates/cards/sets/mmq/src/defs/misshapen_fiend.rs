use crate::ids::MISSHAPEN_FIEND;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Misshapen Fiend: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISSHAPEN_FIEND,
        "Misshapen Fiend",
        "{1}{B}",
        &["Horror", "Mercenary"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
}
