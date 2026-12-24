use crate::ids::PREEMPTIVE_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Preemptive Strike: Counter target creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PREEMPTIVE_STRIKE, "Preemptive Strike", "{1}{U}")
        .spell(vec![TargetSpec::creature_spell()], Effect::counter(0))
}
