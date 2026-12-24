use crate::ids::LAST_GASP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Last Gasp: Target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAST_GASP, "Last Gasp", "{1}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, -3))
}
