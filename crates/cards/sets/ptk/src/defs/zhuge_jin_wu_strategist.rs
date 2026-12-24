use crate::helpers::*;
use crate::ids::ZHUGE_JIN_WU_STRATEGIST;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Zhuge Jin, Wu Strategist: {T}: Target creature can't be blocked this turn. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZHUGE_JIN_WU_STRATEGIST, "Zhuge Jin, Wu Strategist", "{1}{U}{U}", &["Human", "Advisor"], 1, 1).legendary().with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked))).with_text("{T}: Target creature can't be blocked this turn. Activate only during your turn, before attackers are declared."))
}
