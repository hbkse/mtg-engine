use crate::ids::PREDATOR_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Predator Dragon: Flying, haste
// Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with twice that many +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PREDATOR_DRAGON,
        "Predator Dragon",
        "{3}{R}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::devour(2))
}
