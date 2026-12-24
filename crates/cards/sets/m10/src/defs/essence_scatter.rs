use crate::ids::ESSENCE_SCATTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Essence Scatter: Counter target creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESSENCE_SCATTER, "Essence Scatter", "{1}{U}")
        .spell(vec![TargetSpec::creature_spell()], Effect::counter(0))
}
