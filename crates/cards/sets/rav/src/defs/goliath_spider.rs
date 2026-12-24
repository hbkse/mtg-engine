use crate::ids::GOLIATH_SPIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Goliath Spider: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLIATH_SPIDER,
        "Goliath Spider",
        "{6}{G}{G}",
        &["Spider"],
        7,
        6,
    )
    .with_keywords(&[Keyword::Reach])
}
