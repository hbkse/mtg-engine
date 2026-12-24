use crate::ids::SOMBERWALD_DRYAD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Somberwald Dryad: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOMBERWALD_DRYAD,
        "Somberwald Dryad",
        "{1}{G}",
        &["Dryad"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Forestwalk])
}
