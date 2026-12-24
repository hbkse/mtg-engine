use crate::helpers::*;
use crate::ids::CAO_CAO_LORD_OF_WEI;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Cao Cao, Lord of Wei: {T}: Target opponent discards two cards. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAO_CAO_LORD_OF_WEI, "Cao Cao, Lord of Wei", "{3}{B}{B}", &["Human", "Soldier"], 3, 3).legendary().with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::opponent()], discard_for(2, PlayerRef::Target(0)))).with_text("{T}: Target opponent discards two cards. Activate only during your turn, before attackers are declared."))
}
