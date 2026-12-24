use crate::ids::STORMBLOOD_BERSERKER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Stormblood Berserker: Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters with two +1/+1 counters on it.)
// Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMBLOOD_BERSERKER,
        "Stormblood Berserker",
        "{1}{R}",
        &["Human", "Berserker"],
        1,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(Ability::bloodthirst(2))
}
