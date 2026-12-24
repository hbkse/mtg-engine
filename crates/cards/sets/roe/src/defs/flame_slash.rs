use crate::ids::FLAME_SLASH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Flame Slash: Flame Slash deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAME_SLASH, "Flame Slash", "{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
}
