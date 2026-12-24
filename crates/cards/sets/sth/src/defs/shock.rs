use crate::ids::SHOCK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Shock: Shock deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHOCK, "Shock", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
