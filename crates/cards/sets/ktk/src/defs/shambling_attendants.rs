use crate::ids::SHAMBLING_ATTENDANTS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Shambling Attendants: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAMBLING_ATTENDANTS,
        "Shambling Attendants",
        "{7}{B}",
        &["Zombie"],
        3,
        5,
    )
    .with_keywords(&[Delve, Deathtouch])
}
