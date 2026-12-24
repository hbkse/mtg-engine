use crate::ids::LIGHTNING_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lightning Strike: Lightning Strike deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTNING_STRIKE, "Lightning Strike", "{1}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
