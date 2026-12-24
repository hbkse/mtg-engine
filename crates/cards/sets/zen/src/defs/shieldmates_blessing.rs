use crate::ids::SHIELDMATES_BLESSING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shieldmate's Blessing: Prevent the next 3 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHIELDMATES_BLESSING, "Shieldmate's Blessing", "{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::prevent_next_damage_to_target(0, Amount::Fixed(3)),
    )
}
