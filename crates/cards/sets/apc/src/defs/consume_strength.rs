use crate::ids::CONSUME_STRENGTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Consume Strength: Target creature gets +2/+2 until end of turn. Another target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSUME_STRENGTH, "Consume Strength", "{1}{B}{G}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::seq(vec![Effect::pump(0, 2, 2), Effect::pump(1, -2, -2)]),
    )
}
