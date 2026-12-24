use crate::ids::REALITY_HEMORRHAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Reality Hemorrhage: Devoid (This card has no color.)
// Reality Hemorrhage deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REALITY_HEMORRHAGE, "Reality Hemorrhage", "{1}{R}")
        .devoid()
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
