use crate::ids::CONSUMING_AETHERBORN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Consuming Aetherborn: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSUMING_AETHERBORN,
        "Consuming Aetherborn",
        "{3}{B}",
        &["Aetherborn", "Vampire"],
        2,
        2,
    )
    .with_backup(1, vec![Ability::Keyword(Keyword::Lifelink)])
}
