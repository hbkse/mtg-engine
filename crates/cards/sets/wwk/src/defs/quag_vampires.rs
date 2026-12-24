use crate::helpers::*;
use crate::ids::QUAG_VAMPIRES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Quag Vampires: Multikicker {1}{B} (You may pay an additional {1}{B} any number of times as you cast this spell.)
// Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// This creature enters with a +1/+1 counter on it for each time it was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUAG_VAMPIRES,
        "Quag Vampires",
        "{B}",
        &["Vampire", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::multikicker("{1}{B}"))
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(enters_with_plus_one_counter_per_kick())
}
