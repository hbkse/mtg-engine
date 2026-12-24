use crate::ids::SEARING_WIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Searing Wind: Searing Wind deals 10 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEARING_WIND, "Searing Wind", "{8}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(10, 0))
}
