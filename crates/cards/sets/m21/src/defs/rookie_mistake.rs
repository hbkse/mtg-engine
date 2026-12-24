use crate::ids::ROOKIE_MISTAKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rookie Mistake: Until end of turn, target creature gets +0/+2 and another target creature gets -2/-0.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROOKIE_MISTAKE, "Rookie Mistake", "{U}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::seq(vec![Effect::pump(0, 0, 2), Effect::pump(1, -2, 0)]),
    )
}
