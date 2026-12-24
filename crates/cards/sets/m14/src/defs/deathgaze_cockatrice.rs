use crate::ids::DEATHGAZE_COCKATRICE;
use mtg_engine_core::ability::Keyword::{Deathtouch, Flying};
use mtg_engine_core::card::CardDefinition;

// Deathgaze Cockatrice: Flying
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHGAZE_COCKATRICE,
        "Deathgaze Cockatrice",
        "{2}{B}{B}",
        &["Cockatrice"],
        2,
        2,
    )
    .with_keywords(&[Flying, Deathtouch])
}
