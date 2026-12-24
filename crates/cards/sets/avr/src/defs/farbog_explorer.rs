use crate::ids::FARBOG_EXPLORER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Farbog Explorer: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FARBOG_EXPLORER,
        "Farbog Explorer",
        "{2}{W}",
        &["Human", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Swampwalk])
}
