use crate::ids::OVERKILL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Overkill: Target creature gets -0/-9999 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OVERKILL, "Overkill", "{2}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 0, -9999))
}
