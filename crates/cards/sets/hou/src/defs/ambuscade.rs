use crate::helpers::*;
use crate::ids::AMBUSCADE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ambuscade: Target creature you control gets +1/+0 until end of turn. It deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AMBUSCADE, "Ambuscade", "{2}{G}").spell(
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
