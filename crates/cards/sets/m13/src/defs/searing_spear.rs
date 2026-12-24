use crate::ids::SEARING_SPEAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Searing Spear: Searing Spear deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEARING_SPEAR, "Searing Spear", "{1}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
