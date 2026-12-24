use crate::ids::MARSH_THREADER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Marsh Threader: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARSH_THREADER,
        "Marsh Threader",
        "{1}{W}",
        &["Kor", "Scout"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Swampwalk])
}
