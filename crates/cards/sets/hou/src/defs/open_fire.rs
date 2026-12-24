use crate::ids::OPEN_FIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Open Fire: Open Fire deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OPEN_FIRE, "Open Fire", "{2}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
