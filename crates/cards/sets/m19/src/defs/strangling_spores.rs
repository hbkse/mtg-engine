use crate::ids::STRANGLING_SPORES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Strangling Spores: Target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STRANGLING_SPORES, "Strangling Spores", "{3}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, -3))
}
