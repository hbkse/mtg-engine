use crate::helpers::*;
use crate::ids::ROCKY_REBUKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Rocky Rebuke: Target creature you control deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROCKY_REBUKE, "Rocky Rebuke", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls(),
        ],
        deals_its(0, 1, Quantity::Power),
    )
}
