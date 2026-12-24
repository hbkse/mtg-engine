use crate::helpers::*;
use crate::ids::RABID_BITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Rabid Bite: Target creature you control deals damage equal to its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RABID_BITE, "Rabid Bite", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creatures()),
        ],
        deals_its(0, 1, Quantity::Power),
    )
}
