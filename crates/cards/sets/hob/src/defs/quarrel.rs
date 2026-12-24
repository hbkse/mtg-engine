use crate::helpers::*;
use crate::ids::QUARREL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Quarrel: Target creature you control deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(QUARREL, "Quarrel", "{1}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(opponents_creature()).separate_word(),
        ],
        deals_its(0, 1, Quantity::Power),
    )
}
