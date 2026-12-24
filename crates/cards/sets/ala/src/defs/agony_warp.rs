use crate::ids::AGONY_WARP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Agony Warp: Target creature gets -3/-0 until end of turn.
// Target creature gets -0/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AGONY_WARP, "Agony Warp", "{U}{B}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![Effect::pump(0, -3, 0), Effect::pump(1, 0, -3)]),
    )
}
