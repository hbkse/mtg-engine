use crate::helpers::*;
use crate::ids::APEX_HAWKS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Apex Hawks: Multikicker {1}{W} (You may pay an additional {1}{W} any number of times as you cast this spell.)
// Flying
// This creature enters with a +1/+1 counter on it for each time it was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(APEX_HAWKS, "Apex Hawks", "{2}{W}", &["Bird"], 2, 2)
        .with_ability(Ability::multikicker("{1}{W}"))
        .with_keywords(&[Keyword::Flying])
        .with_ability(enters_with_plus_one_counter_per_kick())
}
