use crate::ids::SWERVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swerve: Change the target of target spell with a single target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWERVE, "Swerve", "{U}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_single_target(),
        )],
        Effect::change_target(0),
    )
}
