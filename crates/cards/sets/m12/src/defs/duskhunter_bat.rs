use crate::ids::DUSKHUNTER_BAT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Duskhunter Bat: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUSKHUNTER_BAT, "Duskhunter Bat", "{1}{B}", &["Bat"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(Ability::bloodthirst(1))
}
