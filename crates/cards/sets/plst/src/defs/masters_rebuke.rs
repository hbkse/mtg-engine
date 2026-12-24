use crate::helpers::*;
use crate::ids::MASTERS_REBUKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Master's Rebuke: Target creature you control deals damage equal to its power to target creature or planeswalker you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MASTERS_REBUKE, "Master's Rebuke", "{1}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(creature_or_planeswalker().opponent_controls()),
        ],
        deals_its(0, 1, Quantity::Power),
    )
}
