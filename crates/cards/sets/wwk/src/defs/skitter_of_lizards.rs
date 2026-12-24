use crate::helpers::*;
use crate::ids::SKITTER_OF_LIZARDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Skitter of Lizards: Multikicker {1}{R} (You may pay an additional {1}{R} any number of times as you cast this spell.)
// Haste
// This creature enters with a +1/+1 counter on it for each time it was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTER_OF_LIZARDS,
        "Skitter of Lizards",
        "{R}",
        &["Lizard"],
        1,
        1,
    )
    .with_ability(Ability::multikicker("{1}{R}"))
    .with_keywords(&[Keyword::Haste])
    .with_ability(enters_with_plus_one_counter_per_kick())
}
