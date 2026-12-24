use crate::ids::SCUZZBACK_MARAUDERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Scuzzback Marauders: Trample
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCUZZBACK_MARAUDERS,
        "Scuzzback Marauders",
        "{4}{R/G}",
        &["Goblin", "Warrior"],
        5,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::persist())
}
