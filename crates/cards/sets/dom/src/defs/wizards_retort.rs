use crate::helpers::*;
use crate::ids::WIZARDS_RETORT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wizard's Retort: This spell costs {1} less to cast if you control a Wizard.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WIZARDS_RETORT, "Wizard's Retort", "{1}{U}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(you_control_one(
                ObjectFilter::permanent().subtype("Wizard").you_control(),
            )),
        })
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
