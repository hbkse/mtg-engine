use crate::ids::GOLDEN_SCALE_AERONAUT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Golden-Scale Aeronaut: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDEN_SCALE_AERONAUT,
        "Golden-Scale Aeronaut",
        "{4}{W}",
        &["Dwarf", "Pilot"],
        2,
        3,
    )
    .with_backup(1, vec![Ability::Keyword(Keyword::Flying)])
}
