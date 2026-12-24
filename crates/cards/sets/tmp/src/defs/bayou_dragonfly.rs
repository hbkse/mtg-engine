use crate::ids::BAYOU_DRAGONFLY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bayou Dragonfly: Flying; swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAYOU_DRAGONFLY,
        "Bayou Dragonfly",
        "{1}{G}",
        &["Insect"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Swampwalk])
}
