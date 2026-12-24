use crate::ids::SEEDS_OF_STRENGTH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Seeds of Strength: Target creature gets +1/+1 until end of turn. Target creature gets +1/+1 until end of turn. Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEEDS_OF_STRENGTH, "Seeds of Strength", "{G}{W}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().separate_word(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::pump(1, 1, 1),
            Effect::pump(2, 1, 1),
        ]),
    )
}
