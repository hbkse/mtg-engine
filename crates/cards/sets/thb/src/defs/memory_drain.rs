use crate::ids::MEMORY_DRAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Memory Drain: Counter target spell. Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MEMORY_DRAIN, "Memory Drain", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![Effect::counter(0), Effect::scry(2)]),
    )
}
