use crate::ids::CANCEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Cancel: Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CANCEL, "Cancel", "{1}{U}{U}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
