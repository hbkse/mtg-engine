use crate::helpers::*;
use crate::ids::GRENDEL_SPAWN_OF_KNULL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Grendel, Spawn of Knull: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRENDEL_SPAWN_OF_KNULL,
        "Grendel, Spawn of Knull",
        "{3}{B}",
        &["Symbiote", "Dragon", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
}
