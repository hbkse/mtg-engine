use crate::ids::TALARIAN_HOOK_SPIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Talarian Hook Spider: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALARIAN_HOOK_SPIDER,
        "Talarian Hook Spider",
        "{1}{G}",
        &["Spider"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Reach])
}
