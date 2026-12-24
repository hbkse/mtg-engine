use crate::ids::FALSE_SUMMONING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// False Summoning: Counter target creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FALSE_SUMMONING, "False Summoning", "{1}{U}")
        .spell(vec![TargetSpec::creature_spell()], Effect::counter(0))
}
