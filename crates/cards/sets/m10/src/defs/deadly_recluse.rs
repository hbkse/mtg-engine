use crate::ids::DEADLY_RECLUSE;
use mtg_engine_core::ability::Keyword::{Deathtouch, Reach};
use mtg_engine_core::card::CardDefinition;

// Deadly Recluse: Reach (This creature can block creatures with flying.)
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADLY_RECLUSE,
        "Deadly Recluse",
        "{1}{G}",
        &["Spider"],
        1,
        2,
    )
    .with_keywords(&[Reach, Deathtouch])
}
