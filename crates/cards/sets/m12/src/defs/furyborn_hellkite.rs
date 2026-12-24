use crate::ids::FURYBORN_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Furyborn Hellkite: Bloodthirst 6 (If an opponent was dealt damage this turn, this creature enters with six +1/+1 counters on it.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURYBORN_HELLKITE,
        "Furyborn Hellkite",
        "{4}{R}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::bloodthirst(6))
}
