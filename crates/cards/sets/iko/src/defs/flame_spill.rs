use crate::ids::FLAME_SPILL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Flame Spill: Flame Spill deals 4 damage to target creature. Excess damage is dealt to that creature's controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLAME_SPILL, "Flame Spill", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::damage_with_excess_to(4, 0, PlayerRef::ControllerOfTarget(0)),
    )
}
