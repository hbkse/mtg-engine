use crate::ids::SAIBA_CRYPTOMANCER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Saiba Cryptomancer: Flash
// Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Hexproof
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAIBA_CRYPTOMANCER,
        "Saiba Cryptomancer",
        "{1}{U}",
        &["Moonfolk", "Ninja"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_backup(1, vec![Ability::Keyword(Keyword::Hexproof)])
}
