use crate::ids::SCORCHING_SPEAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Scorching Spear: Scorching Spear deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCORCHING_SPEAR, "Scorching Spear", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}
