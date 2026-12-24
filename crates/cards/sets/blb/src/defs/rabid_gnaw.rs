use crate::helpers::*;
use crate::ids::RABID_GNAW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Quantity};
use mtg_engine_core::target::TargetSpec;

// Rabid Gnaw: Target creature you control gets +1/+0 until end of turn. Then it deals damage equal to its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RABID_GNAW, "Rabid Gnaw", "{1}{R}").spell(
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
