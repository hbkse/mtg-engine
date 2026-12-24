use crate::helpers::*;
use crate::ids::WU_LONGBOWMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Wu Longbowman: {T}: This creature deals 1 damage to any target. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WU_LONGBOWMAN, "Wu Longbowman", "{2}{U}", &["Human", "Soldier", "Archer"], 1, 1).with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::any_target()], Effect::damage(1, 0))).with_text("{T}: This creature deals 1 damage to any target. Activate only during your turn, before attackers are declared."))
}
