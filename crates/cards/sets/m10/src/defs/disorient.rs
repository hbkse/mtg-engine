use crate::ids::DISORIENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Disorient: Target creature gets -7/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISORIENT, "Disorient", "{3}{U}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -7, 0))
}
