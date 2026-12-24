use crate::ids::UNFRIENDLY_FIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unfriendly Fire: Unfriendly Fire deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNFRIENDLY_FIRE, "Unfriendly Fire", "{4}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
