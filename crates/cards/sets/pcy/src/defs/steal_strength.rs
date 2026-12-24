use crate::ids::STEAL_STRENGTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Steal Strength: Target creature gets +1/+1 until end of turn. Another target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STEAL_STRENGTH, "Steal Strength", "{1}{B}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().different_from_target(0),
        ],
        Effect::seq(vec![Effect::pump(0, 1, 1), Effect::pump(1, -1, -1)]),
    )
}
