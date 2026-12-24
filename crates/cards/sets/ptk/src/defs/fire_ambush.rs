use crate::ids::FIRE_AMBUSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fire Ambush: Fire Ambush deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIRE_AMBUSH, "Fire Ambush", "{1}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
