use crate::helpers::*;
use crate::ids::KONGMINGS_CONTRAPTIONS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kongming's Contraptions: {T}: This creature deals 2 damage to target attacking creature. Activate only during the declare attackers step and only if you've been attacked this step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KONGMINGS_CONTRAPTIONS, "Kongming's Contraptions", "{3}{W}", &["Human", "Soldier"], 2, 4).with_ability(if_attacked_this_step(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().attacking())], Effect::damage(2, 0))).with_text("{T}: This creature deals 2 damage to target attacking creature. Activate only during the declare attackers step and only if you've been attacked this step."))
}
