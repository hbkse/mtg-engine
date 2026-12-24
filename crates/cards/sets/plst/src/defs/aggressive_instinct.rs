use crate::helpers::*;
use crate::ids::AGGRESSIVE_INSTINCT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Aggressive Instinct: Target creature you control deals damage equal to its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AGGRESSIVE_INSTINCT, "Aggressive Instinct", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creatures()),
        ],
        deals_its(0, 1, Quantity::Power),
    )
}
