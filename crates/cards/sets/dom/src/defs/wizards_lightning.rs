use crate::helpers::*;
use crate::ids::WIZARDS_LIGHTNING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wizard's Lightning: This spell costs {2} less to cast if you control a Wizard.
// Wizard's Lightning deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WIZARDS_LIGHTNING, "Wizard's Lightning", "{2}{R}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(you_control_one(
                ObjectFilter::permanent().subtype("Wizard").you_control(),
            )),
        })
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
