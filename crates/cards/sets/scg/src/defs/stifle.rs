use crate::ids::STIFLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stifle: Counter target activated or triggered ability. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STIFLE, "Stifle", "{U}").spell(
        vec![mtg_engine_core::target::TargetSpec::stack_ability()],
        Effect::counter(0),
    )
}
