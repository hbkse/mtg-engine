use crate::ids::DEFLECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deflection: Change the target of target spell with a single target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFLECTION, "Deflection", "{3}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_single_target(),
        )],
        Effect::change_target(0),
    )
}
