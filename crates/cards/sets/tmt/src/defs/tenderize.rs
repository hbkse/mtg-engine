use crate::helpers::*;
use crate::ids::TENDERIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Tenderize: Target creature you control deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TENDERIZE, "Tenderize", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls(),
        ],
        deals_its(0, 1, Quantity::Power),
    )
}
