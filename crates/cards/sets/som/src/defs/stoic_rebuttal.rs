use crate::helpers::*;
use crate::ids::STOIC_REBUTTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Stoic Rebuttal: Metalcraft — This spell costs {1} less to cast if you control three or more artifacts.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STOIC_REBUTTAL, "Stoic Rebuttal", "{1}{U}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(metalcraft()),
        })
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
