use crate::ids::FEARLESS_SKALD;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike};
use mtg_engine_core::card::CardDefinition;

// Fearless Skald: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Double strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEARLESS_SKALD,
        "Fearless Skald",
        "{4}{R}",
        &["Dwarf", "Berserker"],
        3,
        2,
    )
    .with_backup(1, vec![Ability::Keyword(DoubleStrike)])
}
