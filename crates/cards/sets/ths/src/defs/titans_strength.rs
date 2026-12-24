use crate::ids::TITANS_STRENGTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Titan's Strength: Target creature gets +3/+1 until end of turn. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TITANS_STRENGTH, "Titan's Strength", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 3, 1), Effect::scry(1)]),
    )
}
