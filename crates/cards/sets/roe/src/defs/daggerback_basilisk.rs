use crate::ids::DAGGERBACK_BASILISK;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;

// Daggerback Basilisk: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAGGERBACK_BASILISK,
        "Daggerback Basilisk",
        "{2}{G}",
        &["Basilisk"],
        2,
        2,
    )
    .with_keywords(&[Deathtouch])
}
