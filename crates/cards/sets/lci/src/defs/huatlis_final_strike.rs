use crate::helpers::*;
use crate::ids::HUATLIS_FINAL_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Quantity};
use mtg_engine_core::target::TargetSpec;

// Huatli's Final Strike: Target creature you control gets +1/+0 until end of turn. It deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUATLIS_FINAL_STRIKE, "Huatli's Final Strike", "{2}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}
