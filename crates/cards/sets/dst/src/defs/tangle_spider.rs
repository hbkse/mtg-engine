use crate::ids::TANGLE_SPIDER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Tangle Spider: Flash (You may cast this spell any time you could cast an instant.)
// Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANGLE_SPIDER,
        "Tangle Spider",
        "{4}{G}{G}",
        &["Spider"],
        3,
        4,
    )
    .with_keywords(&[Flash, Reach])
}
