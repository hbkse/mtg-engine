use crate::ids::FATAL_FUMES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fatal Fumes: Target creature gets -4/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATAL_FUMES, "Fatal Fumes", "{3}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -4, -2))
}
