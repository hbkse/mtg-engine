use crate::ids::REDCAP_HEELSLASHER;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike};
use mtg_engine_core::card::CardDefinition;

// Redcap Heelslasher: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REDCAP_HEELSLASHER,
        "Redcap Heelslasher",
        "{3}{R}",
        &["Goblin", "Rogue"],
        2,
        3,
    )
    .with_backup(1, vec![Ability::Keyword(FirstStrike)])
}
