use crate::helpers::*;
use crate::ids::SKULDUGGERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Skulduggery: Until end of turn, target creature you control gets +1/+1 and target creature an opponent controls gets -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SKULDUGGERY, "Skulduggery", "{B}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![Effect::pump(0, 1, 1), Effect::pump(1, -1, -1)]),
    )
}
