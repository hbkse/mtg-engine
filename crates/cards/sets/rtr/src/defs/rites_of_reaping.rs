use crate::ids::RITES_OF_REAPING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Rites of Reaping: Target creature gets +3/+3 until end of turn. Another target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITES_OF_REAPING, "Rites of Reaping", "{4}{B}{G}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().different_from_target(0),
        ],
        Effect::seq(vec![Effect::pump(0, 3, 3), Effect::pump(1, -3, -3)]),
    )
}
