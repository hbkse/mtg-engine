use crate::ids::NEGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Negate: Counter target noncreature spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NEGATE, "Negate", "{1}{U}")
        .spell(vec![TargetSpec::noncreature_spell()], Effect::counter(0))
}
