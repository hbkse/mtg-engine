use crate::ids::HOLD_AT_BAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Hold at Bay: Prevent the next 7 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOLD_AT_BAY, "Hold at Bay", "{1}{W}").spell(
        vec![TargetSpec::any_target()],
        DamageShield::to(DamageTo::Target(0))
            .next(Amount::Fixed(7))
            .effect(),
    )
}
