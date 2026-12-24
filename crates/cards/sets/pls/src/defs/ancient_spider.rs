use crate::ids::ANCIENT_SPIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Ancient Spider: Reach (This creature can block creatures with flying.)
// First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCIENT_SPIDER,
        "Ancient Spider",
        "{2}{G}{W}",
        &["Spider"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Reach, Keyword::FirstStrike])
}
