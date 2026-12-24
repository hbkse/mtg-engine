use crate::ids::FLAME_LASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flame Lash: Flame Lash deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLAME_LASH, "Flame Lash", "{3}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
