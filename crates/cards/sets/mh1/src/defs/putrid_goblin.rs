use crate::ids::PUTRID_GOBLIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Putrid Goblin: Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUTRID_GOBLIN,
        "Putrid Goblin",
        "{1}{B}",
        &["Zombie", "Goblin"],
        2,
        2,
    )
    .with_ability(Ability::persist())
}
