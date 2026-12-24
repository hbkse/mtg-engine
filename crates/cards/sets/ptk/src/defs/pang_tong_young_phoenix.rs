use crate::helpers::*;
use crate::ids::PANG_TONG_YOUNG_PHOENIX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pang Tong, "Young Phoenix": {T}: Target creature gets +0/+2 until end of turn. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PANG_TONG_YOUNG_PHOENIX, "Pang Tong, \"Young Phoenix\"", "{1}{W}{W}", &["Human", "Advisor"], 1, 2).legendary().with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::pump(0, 0, 2))).with_text("{T}: Target creature gets +0/+2 until end of turn. Activate only during your turn, before attackers are declared."))
}
