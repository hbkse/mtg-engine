use crate::ids::SKYSNARE_SPIDER;
use mtg_engine_core::ability::Keyword::{Reach, Vigilance};
use mtg_engine_core::card::CardDefinition;

// Skysnare Spider: Vigilance (Attacking doesn't cause this creature to tap.)
// Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSNARE_SPIDER,
        "Skysnare Spider",
        "{4}{G}{G}",
        &["Spider"],
        6,
        6,
    )
    .with_keywords(&[Vigilance, Reach])
}
