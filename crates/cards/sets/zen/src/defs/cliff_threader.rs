use crate::ids::CLIFF_THREADER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Cliff Threader: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLIFF_THREADER,
        "Cliff Threader",
        "{1}{W}",
        &["Kor", "Scout"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Mountainwalk])
}
