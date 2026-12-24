use crate::helpers::*;
use crate::ids::CLEAR_SHOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Quantity};
use mtg_engine_core::target::TargetSpec;

// Clear Shot: Target creature you control gets +1/+1 until end of turn. It deals damage equal to its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLEAR_SHOT, "Clear Shot", "{2}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}
