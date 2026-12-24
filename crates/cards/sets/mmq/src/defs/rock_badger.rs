use crate::ids::ROCK_BADGER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Rock Badger: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROCK_BADGER,
        "Rock Badger",
        "{4}{R}",
        &["Badger", "Beast"],
        3,
        3,
    )
    .with_keywords(&[Mountainwalk])
}
