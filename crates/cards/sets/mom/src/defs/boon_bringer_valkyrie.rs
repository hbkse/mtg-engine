use crate::ids::BOON_BRINGER_VALKYRIE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::{FirstStrike, Flying, Lifelink};
use mtg_engine_core::card::CardDefinition;

// Boon-Bringer Valkyrie: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following abilities until end of turn.)
// Flying, first strike, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOON_BRINGER_VALKYRIE,
        "Boon-Bringer Valkyrie",
        "{3}{W}{W}",
        &["Angel", "Warrior"],
        4,
        4,
    )
    .with_backup(
        1,
        vec![
            Ability::Keyword(Flying),
            Ability::Keyword(FirstStrike),
            Ability::Keyword(Lifelink),
        ],
    )
}
