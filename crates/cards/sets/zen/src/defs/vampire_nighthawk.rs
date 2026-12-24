use crate::ids::VAMPIRE_NIGHTHAWK;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Vampire Nighthawk: Flying, deathtouch, lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_NIGHTHAWK,
        "Vampire Nighthawk",
        "{1}{B}{B}",
        &["Vampire", "Shaman"],
        2,
        3,
    )
    .with_keywords(&[Flying, Deathtouch, Lifelink])
}
