use crate::helpers::*;
use crate::ids::RELENTLESS_SKAABS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Relentless Skaabs: As an additional cost to cast this spell, exile a creature card from your graveyard.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELENTLESS_SKAABS,
        "Relentless Skaabs",
        "{3}{U}{U}",
        &["Zombie"],
        4,
        4,
    )
    .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
        creature_card_in_your_graveyard(),
    )))
    .with_ability(Ability::undying())
}
