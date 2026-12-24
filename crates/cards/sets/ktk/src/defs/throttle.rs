use crate::ids::THROTTLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Throttle: Target creature gets -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THROTTLE, "Throttle", "{4}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -4, -4))
}
