use crate::ids::GREATER_BASILISK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Greater Basilisk: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREATER_BASILISK,
        "Greater Basilisk",
        "{3}{G}{G}",
        &["Basilisk"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Deathtouch])
}
