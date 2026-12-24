use crate::helpers::*;
use crate::ids::SEAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sear: Sear deals 4 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEAR, "Sear", "{1}{R}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::damage(4, 0),
    )
}
