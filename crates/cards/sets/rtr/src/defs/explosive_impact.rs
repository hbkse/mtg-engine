use crate::ids::EXPLOSIVE_IMPACT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Explosive Impact: Explosive Impact deals 5 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPLOSIVE_IMPACT, "Explosive Impact", "{5}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(5, 0))
}
