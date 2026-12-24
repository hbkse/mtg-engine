use crate::ids::REMOVE_SOUL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Remove Soul: Counter target creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REMOVE_SOUL, "Remove Soul", "{1}{U}")
        .spell(vec![TargetSpec::creature_spell()], Effect::counter(0))
}
