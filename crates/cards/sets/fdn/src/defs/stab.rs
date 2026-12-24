use crate::ids::STAB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Stab: Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STAB, "Stab", "{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -2, -2))
}
