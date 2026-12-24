use crate::helpers::*;
use crate::ids::ENCLAVE_ELITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Enclave Elite: Multikicker {1}{U} (You may pay an additional {1}{U} any number of times as you cast this spell.)
// Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// This creature enters with a +1/+1 counter on it for each time it was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENCLAVE_ELITE,
        "Enclave Elite",
        "{2}{U}",
        &["Merfolk", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::multikicker("{1}{U}"))
    .with_keywords(&[Keyword::Islandwalk])
    .with_ability(enters_with_plus_one_counter_per_kick())
}
