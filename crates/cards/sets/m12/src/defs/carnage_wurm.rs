use crate::ids::CARNAGE_WURM;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Carnage Wurm: Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1 counters on it.)
// Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARNAGE_WURM, "Carnage Wurm", "{6}{G}", &["Wurm"], 6, 6)
        .with_keywords(&[Trample])
        .with_ability(Ability::bloodthirst(3))
}
