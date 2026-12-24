use crate::ids::FLATTEN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Flatten: Target creature gets -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLATTEN, "Flatten", "{3}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -4, -4))
}
