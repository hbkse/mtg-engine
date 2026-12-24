use crate::ids::COUNTERSPELL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Counterspell: Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COUNTERSPELL, "Counterspell", "{U}{U}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
