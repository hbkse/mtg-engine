use crate::helpers::*;
use crate::ids::WOLF_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Quantity};
use mtg_engine_core::target::TargetSpec;

// Wolf Strike: Target creature you control gets +2/+0 until end of turn if it's night. Then it deals damage equal to its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WOLF_STRIKE, "Wolf Strike", "{2}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::when(Condition::is_night(), Effect::pump(0, 2, 0)),
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}
