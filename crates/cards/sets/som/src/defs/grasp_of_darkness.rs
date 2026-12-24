use crate::ids::GRASP_OF_DARKNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Grasp of Darkness: Target creature gets -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRASP_OF_DARKNESS, "Grasp of Darkness", "{B}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -4, -4))
}
