use crate::helpers::*;
use crate::ids::XUN_YU_WEI_ADVISOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Xun Yu, Wei Advisor: {T}: Target creature you control gets +2/+0 until end of turn. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(XUN_YU_WEI_ADVISOR, "Xun Yu, Wei Advisor", "{1}{B}{B}", &["Human", "Advisor"], 1, 1).legendary().with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature().you_control()], Effect::pump(0, 2, 0))).with_text("{T}: Target creature you control gets +2/+0 until end of turn. Activate only during your turn, before attackers are declared."))
}
