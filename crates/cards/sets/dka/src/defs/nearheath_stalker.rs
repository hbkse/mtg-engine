use crate::ids::NEARHEATH_STALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Nearheath Stalker: Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEARHEATH_STALKER,
        "Nearheath Stalker",
        "{4}{R}",
        &["Vampire", "Rogue"],
        4,
        1,
    )
    .with_ability(Ability::undying())
}
