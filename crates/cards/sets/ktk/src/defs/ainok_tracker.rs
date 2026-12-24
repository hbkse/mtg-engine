use crate::ids::AINOK_TRACKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Ainok Tracker: First strike
// Morph {4}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AINOK_TRACKER,
        "Ainok Tracker",
        "{5}{R}",
        &["Dog", "Scout"],
        3,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::morph("{4}{R}"))
}
