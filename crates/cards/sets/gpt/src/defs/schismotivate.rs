use crate::ids::SCHISMOTIVATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Schismotivate: Target creature gets +4/+0 until end of turn. Another target creature gets -4/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCHISMOTIVATE, "Schismotivate", "{1}{U}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::seq(vec![Effect::pump(0, 4, 0), Effect::pump(1, -4, 0)]),
    )
}
