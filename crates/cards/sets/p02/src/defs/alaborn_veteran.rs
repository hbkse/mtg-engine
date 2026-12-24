use crate::helpers::*;
use crate::ids::ALABORN_VETERAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Alaborn Veteran: {T}: Target creature gets +2/+2 until end of turn. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALABORN_VETERAN, "Alaborn Veteran", "{2}{W}", &["Human", "Knight"], 2, 2).with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::pump(0, 2, 2))).with_text("{T}: Target creature gets +2/+2 until end of turn. Activate only during your turn, before attackers are declared."))
}
