use crate::ids::DISFIGURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disfigure: Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISFIGURE, "Disfigure", "{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::pump(0, -2, -2),
    )
}
