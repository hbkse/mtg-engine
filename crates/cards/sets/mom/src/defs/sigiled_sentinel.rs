use crate::ids::SIGILED_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sigiled Sentinel: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGILED_SENTINEL,
        "Sigiled Sentinel",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_backup(1, vec![Ability::Keyword(Keyword::Vigilance)])
}
